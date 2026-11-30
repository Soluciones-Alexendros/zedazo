//! W3-T4: descarga de artefactos en streaming y presupuestos básicos.

use std::fs;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tempfile::tempdir;
use tower::ServiceExt;
use zedazo_api::app::{self, AppState};
use zedazo_api::dto::{InputMeta, JobManifest, JobRecord, JobStatus, RulesMeta};
use zedazo_api::jobs::now_rfc3339;
use zedazo_core::application::process::{ArtifactKind, CancellationToken};

async fn insert_completed_job(state: &AppState, job_id: &str, vcf_len: usize) {
    state.storage.ensure_job_dir(job_id).unwrap();
    let dir = state.storage.job_dir(job_id);
    let mut body = String::from("BEGIN:VCARD\nVERSION:4.0\nUID:big\nFN:Big\n");
    body.push_str(&"x".repeat(vcf_len.saturating_sub(body.len() + 30)));
    body.push_str("\nEND:VCARD\n");
    fs::write(dir.join("output.vcf"), &body).unwrap();

    let record = JobRecord {
        manifest: JobManifest {
            job_id: job_id.to_string(),
            status: JobStatus::Completed,
            display_name: None,
            created_at: now_rfc3339(),
            started_at: Some(now_rfc3339()),
            completed_at: Some(now_rfc3339()),
            core_version: "0.6.4".into(),
            input: InputMeta {
                original_name: "big.vcf".into(),
                sha256: "abc".into(),
                bytes: body.len() as u64,
                source_detected: None,
                vcard_version: None,
                upload_id: "00000000-0000-7000-8000-000000000001".into(),
            },
            rules: RulesMeta {
                mode: "builtin".into(),
                sha256: None,
            },
            summary: None,
            artifacts: vec!["vcf".into()],
            error: None,
            retention_hours: 24,
            config_toml: None,
            persisted_at: Some(now_rfc3339()),
            persisted: true,
            retryable: false,
        },
        contact_views: vec![],
        duplicate_groups: vec![],
        warnings: vec![],
        cancel: CancellationToken::new(),
        requested_artifacts: vec![ArtifactKind::Vcf],
        config_toml: None,
    };
    state.jobs.write().await.insert(job_id.to_string(), record);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn large_artifact_downloads_complete_body() {
    let dir = tempdir().unwrap();
    let state = AppState::new(dir.path().to_path_buf(), 52_428_800, 24).unwrap();
    let job_id = "01900000-0000-7000-8000-0000000000b1";
    insert_completed_job(&state, job_id, 8 * 1024 * 1024).await;

    let res = app::router(state)
        .oneshot(
            Request::builder()
                .header(axum::http::header::HOST, "127.0.0.1:8080")
                .uri(format!("/api/v1/jobs/{job_id}/artifacts/vcf"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(body.len() > 8 * 1024 * 1024 - 64, "cuerpo completo");
    assert!(body.starts_with(b"BEGIN:VCARD"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_artifact_returns_404() {
    let dir = tempdir().unwrap();
    let state = AppState::new(dir.path().to_path_buf(), 52_428_800, 24).unwrap();
    let job_id = "01900000-0000-7000-8000-0000000000b2";
    insert_completed_job(&state, job_id, 128).await;

    let res = app::router(state)
        .oneshot(
            Request::builder()
                .header(axum::http::header::HOST, "127.0.0.1:8080")
                .uri(format!("/api/v1/jobs/{job_id}/artifacts/csv"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn artifact_of_non_completed_job_is_conflict() {
    let dir = tempdir().unwrap();
    let state = AppState::new(dir.path().to_path_buf(), 52_428_800, 24).unwrap();
    let job_id = "01900000-0000-7000-8000-0000000000b3";
    insert_completed_job(&state, job_id, 128).await;
    {
        let mut jobs = state.jobs.write().await;
        jobs.get_mut(job_id).unwrap().manifest.status = JobStatus::Failed;
    }

    let res = app::router(state)
        .oneshot(
            Request::builder()
                .header(axum::http::header::HOST, "127.0.0.1:8080")
                .uri(format!("/api/v1/jobs/{job_id}/artifacts/vcf"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);
}
