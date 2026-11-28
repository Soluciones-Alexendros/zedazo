//! W3-T5: matriz de seguridad HTTP real (auth, CORS, Host, CSP, cache).
//!
//! Complementa auth_http.rs / cors_host.rs con casos de preflight, cookie,
//! precedencia bearer/cookie y cabeceras en respuestas de error.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use http_body_util::BodyExt;
use tempfile::tempdir;
use tower::ServiceExt;
use zedazo_api::app::{self, AppState};
use zedazo_api::auth::AuthConfig;

const TOKEN: &str = "matrix-token-1234567890";

fn state(dir: &std::path::Path) -> AppState {
    AppState::new_with_auth(
        dir.to_path_buf(),
        1_000_000,
        32,
        24,
        AuthConfig::token(TOKEN, false),
    )
    .unwrap()
}

async fn send(state: AppState, req: Request<Body>) -> axum::response::Response {
    app::router(state).oneshot(req).await.unwrap()
}

fn req(method: &str, uri: &str) -> Request<Body> {
    Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn matrix_no_credential_401() {
    let dir = tempdir().unwrap();
    for uri in [
        "/api/v1/version",
        "/api/v1/jobs",
        "/api/v1/jobs/01900000-0000-7000-8000-000000000001/contacts",
        "/api/v1/jobs/01900000-0000-7000-8000-000000000001/artifacts/vcf",
        "/api/v1/jobs/01900000-0000-7000-8000-000000000001/events",
    ] {
        let res = send(state(dir.path()), req("GET", uri)).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[tokio::test]
async fn matrix_wrong_bearer_401() {
    let dir = tempdir().unwrap();
    let r = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::AUTHORIZATION, "Bearer wrong-token")
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn matrix_valid_bearer_200() {
    let dir = tempdir().unwrap();
    let r = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn matrix_login_sets_httponly_cookie_and_cookie_auth_works() {
    let dir = tempdir().unwrap();
    let login = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .method("POST")
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!("{{\"token\":\"{TOKEN}\"}}")))
        .unwrap();
    let res = send(state(dir.path()), login).await;
    assert!(matches!(
        res.status(),
        StatusCode::OK | StatusCode::NO_CONTENT
    ));

    let set_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .expect("Set-Cookie")
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.to_lowercase().contains("httponly"));
    assert!(set_cookie.to_lowercase().contains("samesite=strict"));
    assert!(set_cookie.to_lowercase().contains("zedazo_auth="));

    // Extraer par cookie=valor.
    let cookie = set_cookie.split(';').next().unwrap().to_string();
    let r = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::COOKIE, cookie)
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn matrix_logout_clears_cookie() {
    let dir = tempdir().unwrap();
    let res = send(
        state(dir.path()),
        Request::builder()
            .header(header::HOST, "127.0.0.1:8080")
            .method("POST")
            .uri("/api/v1/auth/logout")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert!(matches!(
        res.status(),
        StatusCode::OK | StatusCode::NO_CONTENT
    ));
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .expect("Set-Cookie de borrado")
        .to_str()
        .unwrap()
        .to_lowercase();
    assert!(cookie.contains("zedazo_auth="));
    assert!(cookie.contains("max-age=0") || cookie.contains("expires=thu"));
}

// Nota: la matriz CORS/Origin completa vive en cors_host.rs
// (unsafe_origin_foreign_403, disabled_no_acao_and_foreign_host_403).

#[tokio::test]
async fn matrix_foreign_host_403() {
    let dir = tempdir().unwrap();
    let r = Request::builder()
        .header(header::HOST, "evil.example")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn matrix_cache_control_and_csp_helpers() {
    let dir = tempdir().unwrap();
    let r = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers()
            .get(header::CACHE_CONTROL)
            .map(|v| v.to_str().unwrap()),
        Some("no-store, private")
    );

    // CSP/nosniff/referrer se aplican en la capa de serving (serve.rs);
    // validamos el helper canónico directamente.
    let mut dummy = axum::response::Response::new(Body::empty());
    zedazo_api::security_headers::apply_headers(&mut dummy);
    let h = dummy.headers();
    assert!(h.get(header::CONTENT_SECURITY_POLICY).is_some(), "CSP");
    assert_eq!(
        h.get(header::X_CONTENT_TYPE_OPTIONS)
            .map(|v| v.to_str().unwrap()),
        Some("nosniff")
    );
    assert_eq!(
        h.get(header::REFERRER_POLICY).map(|v| v.to_str().unwrap()),
        Some("no-referrer")
    );
    assert_eq!(
        h.get(header::X_FRAME_OPTIONS).map(|v| v.to_str().unwrap()),
        Some("DENY")
    );
}

#[tokio::test]
async fn matrix_wipe_requires_auth() {
    let dir = tempdir().unwrap();
    let res = send(
        state(dir.path()),
        Request::builder()
            .header(header::HOST, "127.0.0.1:8080")
            .method("POST")
            .uri("/api/v1/admin/wipe")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn matrix_error_body_does_not_leak_token() {
    let dir = tempdir().unwrap();
    let r = Request::builder()
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::AUTHORIZATION, "Bearer wrong-token-abcdef")
        .uri("/api/v1/version")
        .body(Body::empty())
        .unwrap();
    let res = send(state(dir.path()), r).await;
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_lowercase();
    assert!(!text.contains("wrong-token"));
    assert!(!text.contains(TOKEN));
}
