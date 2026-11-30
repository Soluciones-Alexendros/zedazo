use axum::body::{Body, Bytes};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::Response;
use futures_util::stream::unfold;
use tokio::io::AsyncReadExt;

use crate::app::AppState;
use crate::dto::{parse_artifact_kind, JobStatus};
use zedazo_core::application::process::ArtifactKind;

/// Tamaño de bloque para descarga en streaming (64 KiB).
const DOWNLOAD_CHUNK: usize = 64 * 1024;

pub async fn download(
    State(state): State<AppState>,
    Path((job_id, kind)): Path<(String, String)>,
) -> Result<Response, StatusCode> {
    let jobs = state.jobs.read().await;
    let rec = jobs.get(&job_id).ok_or(StatusCode::NOT_FOUND)?;
    if rec.manifest.status != JobStatus::Completed {
        return Err(StatusCode::CONFLICT);
    }
    let kind = parse_artifact_kind(&kind).ok_or(StatusCode::BAD_REQUEST)?;
    let filename = match kind {
        ArtifactKind::Vcf => "output.vcf",
        ArtifactKind::AuditTsv => "audit.tsv",
        ArtifactKind::StatsJson => "stats.json",
        ArtifactKind::StatsMarkdown => "stats.md",
        ArtifactKind::Csv => "contacts.csv",
        ArtifactKind::Json => "contacts.json",
    };
    let path = state.storage.job_dir(&job_id).join(filename);
    state
        .storage
        .assert_under_root(&path)
        .map_err(|_| StatusCode::FORBIDDEN)?;
    if !path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }
    let ctype = mime_guess::from_path(filename)
        .first_or_octet_stream()
        .essence_str()
        .to_string();

    // S-03: descarga en streaming para no cargar el artefacto completo en memoria.
    let file = tokio::fs::File::open(&path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let stream = unfold(file, |mut f| async move {
        let mut buf = vec![0u8; DOWNLOAD_CHUNK];
        match f.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<Bytes, std::io::Error>(Bytes::from(buf)), f))
            }
            Err(e) => Some((Err(e), f)),
        }
    });

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, ctype)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
