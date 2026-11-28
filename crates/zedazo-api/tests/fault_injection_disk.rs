//! W3-T3: inyección de fallos de disco y reloj.
//!
//! Comprueba que los fallos de escritura se propagan (nunca éxito silencioso)
//! y que la retención tolera desviaciones de reloj.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tempfile::tempdir;
use zedazo_api::app::AppState;
use zedazo_api::dto::{InputMeta, JobManifest, JobStatus, RulesMeta};
use zedazo_api::jobs::{now_rfc3339, save_manifest_result};
use zedazo_api::retention::should_expire;
use zedazo_api::storage::Storage;

fn is_root() -> bool {
    // SAFETY: geteuid no tiene precondiciones.
    unsafe { libc_geteuid() == 0 }
}

// Enlazado mínimo a geteuid para no añadir dependencia `libc`.
extern "C" {
    #[link_name = "geteuid"]
    fn libc_geteuid() -> u32;
}

fn manifest(job_id: &str, status: JobStatus) -> JobManifest {
    JobManifest {
        job_id: job_id.to_string(),
        status,
        display_name: None,
        created_at: now_rfc3339(),
        started_at: Some(now_rfc3339()),
        completed_at: Some(now_rfc3339()),
        core_version: "0.6.4".into(),
        input: InputMeta {
            original_name: "x.vcf".into(),
            sha256: "abc".into(),
            bytes: 1,
            source_detected: None,
            vcard_version: None,
            upload_id: "00000000-0000-7000-8000-000000000001".into(),
        },
        rules: RulesMeta {
            mode: "builtin".into(),
            sha256: None,
        },
        summary: None,
        artifacts: vec![],
        error: None,
        retention_hours: 24,
        config_toml: None,
        persisted_at: None,
        persisted: false,
        retryable: false,
    }
}

/// Restaura permisos al soltar para que TempDir pueda limpiar.
struct RestorePerms<'a>(&'a Path, u32);
impl Drop for RestorePerms<'_> {
    fn drop(&mut self) {
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(self.1));
    }
}

#[test]
fn atomic_write_fails_on_read_only_dir() {
    if is_root() {
        eprintln!("skip: root ignora permisos 0500");
        return;
    }
    let dir = tempdir().unwrap();
    let ro = dir.path().join("ro");
    fs::create_dir(&ro).unwrap();
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o500)).unwrap();
    let _restore = RestorePerms(&ro, 0o700);

    let target = ro.join("manifest.json");
    let res = Storage::atomic_write(&target, b"{}");
    assert!(res.is_err(), "escritura en dir 0500 debe fallar");
    assert!(!target.exists(), "no debe quedar fichero parcial");
}

#[test]
fn save_manifest_result_propagates_write_error() {
    if is_root() {
        eprintln!("skip: root ignora permisos 0500");
        return;
    }
    let dir = tempdir().unwrap();
    let state = AppState::new(dir.path().to_path_buf(), 1_000_000, 24).unwrap();
    let job_id = "01900000-0000-7000-8000-0000000000a1";
    let job_dir = state.storage.ensure_job_dir(job_id).unwrap();

    fs::set_permissions(&job_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let _restore = RestorePerms(&job_dir, 0o700);

    let m = manifest(job_id, JobStatus::Completed);
    let res = save_manifest_result(&state, &m);
    assert!(
        res.is_err(),
        "save_manifest_result debe propagar EACCES, no ignorarlo"
    );
}

#[test]
fn upload_dir_permissions_block_read_as_other_user_concept() {
    if is_root() {
        eprintln!("skip: root ignora permisos");
        return;
    }
    let dir = tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf()).unwrap();
    let uploads = storage.root.join("uploads");
    let mode = fs::metadata(&uploads).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o700, "uploads debe ser 0700, es {:o}", mode);

    let jobs = storage.root.join("jobs");
    let jmode = fs::metadata(&jobs).unwrap().permissions().mode() & 0o777;
    assert_eq!(jmode, 0o700, "jobs debe ser 0700, es {:o}", jmode);
}

#[test]
fn clock_skew_future_completion_not_expired() {
    // completed_at en el futuro (reloj atrasado 1 año): no debe expirar.
    let m = manifest("01900000-0000-7000-8000-0000000000a2", JobStatus::Completed);
    let now = "2026-01-01T00:00:00Z".parse::<jiff::Timestamp>().unwrap();
    let future = "2027-01-01T00:00:00Z";
    let mut m = m;
    m.completed_at = Some(future.into());
    assert!(!should_expire(&m, 24, now), "futuro no expira");
}

#[test]
fn clock_skew_past_completion_expires() {
    // completed_at muy en el pasado (reloj adelantado): expira.
    let mut m = manifest("01900000-0000-7000-8000-0000000000a3", JobStatus::Completed);
    m.completed_at = Some("2020-01-01T00:00:00Z".into());
    let now = "2026-06-01T00:00:00Z".parse::<jiff::Timestamp>().unwrap();
    assert!(should_expire(&m, 24, now));
}

#[test]
fn clock_skew_within_minutes_does_not_flip_state() {
    let mut m = manifest("01900000-0000-7000-8000-0000000000a4", JobStatus::Completed);
    m.completed_at = Some("2026-06-01T10:05:00Z".into());
    let now = "2026-06-01T10:00:00Z".parse::<jiff::Timestamp>().unwrap();
    assert!(!should_expire(&m, 24, now), "±5 min no debe expirar");
}
