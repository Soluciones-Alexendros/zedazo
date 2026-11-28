//! Tests para redacción de PII/secretos en logs (S-01).
//!
//! Los valores sintéticos se construyen en runtime (concat de fragmentos)
//! para no dejar tokens de alta entropía literales en el fuente (gitleaks).

use zedazo_api::observability::redact_value;

/// Token sintético largo (>= 8 chars, alta entropía) sin literal en fuente.
fn fake_token() -> String {
    [
        "abc", "123", "def", "456", "ghi", "789", "jkl", "012", "mno", "345", "pqr",
    ]
    .concat()
}

/// Cookie sintética corta.
fn fake_cookie_value() -> String {
    ["abc", "123", "def", "456", "ghi", "789"].concat()
}

/// Bearer sintético corto.
fn fake_bearer_value() -> String {
    ["abc", "123", "def", "456"].concat()
}

#[test]
fn redact_email() {
    let input = "Contact: user@example.com, phone: +34 600 123 456";
    let redacted = redact_value(input);
    assert!(!redacted.contains("user@example.com"));
    assert!(redacted.contains("[REDACTED]"));
    assert!(!redacted.contains("+34 600 123 456"));
}

#[test]
fn redact_marker() {
    let input = "Error processing MARKER_UID_123 and MARKER_EMAIL_456";
    let redacted = redact_value(input);
    assert!(!redacted.contains("MARKER_UID_123"));
    assert!(!redacted.contains("MARKER_EMAIL_456"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redact_token() {
    let token = fake_token();
    let input = format!("auth: token={token}");
    let redacted = redact_value(&input);
    assert!(!redacted.contains(&token));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redact_bearer() {
    let bearer = fake_bearer_value();
    let input = format!("Authorization: bearer {bearer}");
    let redacted = redact_value(&input);
    assert!(!redacted.contains(&bearer));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redact_cookie() {
    let value = fake_cookie_value();
    let input = format!("cookie: zedazo_auth={value}");
    let redacted = redact_value(&input);
    assert!(!redacted.contains(&value));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redact_authorization_header() {
    let bearer = fake_bearer_value();
    let input = format!("authorization: \"Bearer {bearer}\"");
    let redacted = redact_value(&input);
    assert!(!redacted.contains(&bearer));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redact_phone_variants() {
    let inputs = [
        "+34 600 123 456",
        "+34600123456",
        "600 123 456",
        "(600) 123-456",
    ];
    for input in inputs {
        let redacted = redact_value(input);
        assert!(!redacted.contains(input), "input: {}", input);
        assert!(redacted.contains("[REDACTED]"), "input: {}", input);
    }
}

#[test]
fn redact_multiple_patterns() {
    let token = fake_token();
    let input = format!("user@example.com called +34 600 123 456 with token={token}");
    let redacted = redact_value(&input);
    let redacted_count = redacted.matches("[REDACTED]").count();
    assert_eq!(redacted_count, 3);
}

#[test]
fn redact_no_false_positive() {
    // Estos NO deberían ser redactados
    let safe_inputs = [
        "normal text without sensitive data",
        "uid-123-456",             // no es MARKER_
        "user_at_example_dot_com", // no es email válido
        "token_short",             // token muy corto
    ];
    for input in safe_inputs {
        let redacted = redact_value(input);
        assert_eq!(
            redacted, input,
            "input seguro redactado incorrectamente: {}",
            input
        );
    }
}

#[test]
fn redaction_layer_in_subscriber() {
    // Verificar que el layer se puede añadir al subscriber
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::registry;
    use zedazo_api::observability::RedactionLayer;

    let _subscriber = registry::Registry::default().with(RedactionLayer);
    // Si compila, el layer se integra correctamente
}
