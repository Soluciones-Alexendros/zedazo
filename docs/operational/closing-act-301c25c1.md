---
version: "1.0.0"
date: "2026-11-29"
status: "Activo"
canonical: false
---

# Acta de cierre — fiabilidad, privacidad y validación

**Rama de integración:** `fix/baseline-vulns-1a351e6` (PR #138)
**Base de trabajo:** `301c25c1` (29-11-2026)
**Alcance:** F-01…F-06, S-01/S-02 del informe de auditoría; oleadas 0–3.
**Fuera de alcance:** CardDAV (ADR-0018), GUI CardDAV, nuevos features.

> Documento histórico: registra lo verificado en esta rama. No sustituye al
> acta histórica [`docs/validation/acta-cierre-operativo.md`](../validation/acta-cierre-operativo.md).

## 1. Hallazgos corregidos

| ID | Corrección | Evidencia |
|----|------------|-----------|
| **F-01** | Recuperación de vistas tras reinicio: `load_views_or_rebuild` (JSON persistido → re-proceso desde VCF si falta/corrupto). `config_toml` persistido en el manifiesto. | `crates/zedazo-api/src/retention.rs`; `tests/retention_restart.rs` |
| **F-02** | Persistencia atómica: `persisted`, `persisted_at`, `retryable`. `Completed` solo tras escribir vistas + manifiesto; fallo → `Failed` retryable. | `jobs/mod.rs`, `dto.rs`; `tests/reliability_fault_injection.rs` |
| **F-03** | Cola de borrados: `flock` + parse estricto (corrupción = error), IDs no canónicos → `quarantine/`. | `storage.rs` |
| **F-04** | Uploads: buffer de detección 4 KiB independiente de fragmentación, `NamedTempFile`, `POST /uploads/{id}/commit`. | `api/uploads.rs`; `tests/upload_limits.rs` |
| **F-05** | Permisos 0700/0600 en creación, wipe y recuperación; uploads heredan 0700. | `storage.rs`; `tests/fault_injection_disk.rs` |
| **F-06** | Validación de configuración antes de `clamp`: rangos, cero, overflow, `data_dir` escribible. | `app.rs`; `tests/reliability_fault_injection.rs` |
| **S-01** | Redacción de PII/secretos: marcadores, emails, teléfonos, tokens, Bearer, cookie. | `observability/mod.rs`; `tests/redaction_test.rs` |
| **S-02** | `Cache-Control: no-store, private` en `/api/v1/*` (salvo health/metrics); Caddy alineado. | `api/cache_control.rs`; `tests/cache_control_http.rs` |

## 2. Validación añadida (oleada 3)

| Área | Test | Cobertura |
|------|------|-----------|
| Corpus | `tests/corpus_compatibility.rs` | 10k Proton/Google/Apple v4; v3 adaptado; ISO-8859-1 y Windows-1252 → UTF-8; 40k `#[ignore]` para release |
| Disco | `tests/fault_injection_disk.rs` | `EACCES` en `atomic_write`/`save_manifest_result`; permisos 0700; reloj ±5 min / ±1 año |
| Límites | `tests/limits_streaming.rs` | Descarga en streaming (64 KiB); 8 MB completo; 404/409 |
| Seguridad | `tests/security_matrix.rs` | 401 en 5 rutas; Bearer válido/erróneo; cookie HttpOnly+SameSite=Strict; logout; Host extranjero; wipe protegido; errores sin token |

## 3. Baseline y cadena de suministro

- `url` 2.5.8 → 2.5.9 (RUSTSEC-2026-0592) y `cookie` 0.18.2 → 0.18.3.
- `deny.toml`: retirado ignore obsoleto `RUSTSEC-2024-0429`.
- `osv-scanner.toml`: 3 GHSA de Next.js 15.5.28 documentadas (mitigadas por `output: "export"`).
- `.gitleaks.toml`: allowlist acotada al fixture sintético de `redaction_test.rs`.

## 4. Distribución (oleada 4)

- `scripts/smoke_ubuntu26.sh`: smoke + acta `SMOKE_UBUNTU26_<sha>.md`, con repetición bajo `unshare -rn`.
- Job CI `desktop-smoke-ubuntu26` en `ubuntu-26.04`.
- `scripts/upgrade_rollback.sh`: sustitución de binario con datos intactos.
- `publish.yml`: firma keyless `cosign` (pin SHA-256) + verificación `cosign verify-blob`.

## 5. Evidencia de CI

- `make ci` local verde (Rust + web build; Playwright local requiere sudo y se ejecuta en CI).
- `ci-gate` verde en GitHub Actions para `770a8a8e` (run `46259449992`; 30 jobs, 0 fallos).
- `cargo test --workspace --all-features --exclude zedazo-desktop`: 32 suites verdes.
- **Smoke Ubuntu 26**: job `desktop-smoke-ubuntu26` en `ubuntu-26.04` verde
  (AppImage real del build de CI): `health` 200, `version` sin Bearer 401,
  `GET /` HTML de la GUI. Aislamiento `unshare -rn` marcado SKIP por
  user namespaces restringidos en el runner; la cobertura sin red se
  mantiene en `desktop-no-network`.

## 6. Riesgos residuales y pendientes

| Riesgo | Estado | Siguiente paso |
|--------|--------|----------------|
| Dominio `zedazo.alexendros.dev` (404 `DEPLOYMENT_NOT_FOUND`) | **Abierto** | Operador: DNS/Caddy/Vercel; verificar landing + TLS + descargas |
| Smoke Ubuntu 26 en CI | **Verde** (run `46259449992`); acta adjunta como artifact `smoke-ubuntu26` | Revalidar en el próximo release publicado |
| Firma cosign | Configurada, **sin release de prueba** | Validar en el próximo tag |
| `flock` entre procesos con fd separados | Limitación documentada | Test de concurrencia multihilo marcado `#[ignore]` |
| `make ci` no incluye Compose/E2E-desktop/SCA | Documentado en AGENTS | `ci-gate` es la fuente de verdad |

## 7. Conclusión

Los bloqueos P0 del informe (recuperación, persistencia, limpieza, uploads,
permisos, config) quedan corregidos con tests que fallan si reaparecen. La
declaración de «operativo y testeado» sigue condicionada a: dominio público
reparado, acta de Ubuntu 26 adjunta y firma verificada en un release real.
