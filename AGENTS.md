---
version: "0.3.2"
date: "2026-09-09"
status: "Activo"
canonical: true
supersedes: "v0.3.1"
---

# AGENTS.md

### Propósito de este documento

- **Objetivos:** Contrato operativo para agentes de código y el rol Mantenedor: fuentes de verdad, autonomía, comandos, CI canónico y Definition of Done.
- **Estructura:** Propósito → destinatario → fuentes de verdad → unidad de trabajo → autonomía → working agreement → comandos → DoD → preferencias → hechos del workspace (incluye equivalencia CI).
- **Contenido a integrar según contexto:** Conserva el contrato Rust/GUI de este repo. No copies un `AGENTS.md` de landing/SaaS ni reescribas jobs maduros (`fmt`, `clippy`, `test`, `check`, `parity`, `web`). Homogeneizamos **nombres** (`quality` / `test` / `smoke`), no la CLI ni el dominio.

**Versión:** 0.3.2  
**Fecha:** 2026-09-09  
**Propósito:** Contrato operativo para agentes de código en este repo.

---

## 1. Destinatario

- Implementas en Rust. El humano dirige, revisa diffs y fusiona.
- Español en commits, PRs y mensajes al humano.
- Una sesión = una unidad cohesiva. PR pequeño. CI verde antes de pedir revisión.

## 2. Fuentes de verdad (orden)

1. [README.md](./README.md)
2. Este archivo
3. Fase activa de [ROADMAP.md](./ROADMAP.md)
4. Requisitos citados en [SPECS.md](./SPECS.md)
5. Capas/CI en [ARCHITECTURE.md](./ARCHITECTURE.md)
6. [DECISIONS.md](./DECISIONS.md) antes de deps nuevas, majors, runners o `panic`/`profile`

NO inventes requisitos. Si falta ancla, paras y preguntas.

## 3. Ficha de unidad de trabajo

```
Objetivo: <resultado verificable>
Traza: <SPECS / ADR / issue>
Alcance: <archivos>
Exclusiones: <qué no harás>
Dependencias: <PR/rama previa>
Pruebas: make ci / cargo test --all-features
Criterio de cierre: jobs quality + test + smoke verdes + criterio SPECS
```

## 4. Autonomía

**Puedes sin preguntar**

- Implementar ítems ya especificados en SPECS + fase activa
- Tests que fijan comportamiento aceptado
- Corregir fmt/clippy/CI causados por tu cambio
- Refactors locales sin cambiar CLI pública

**Requiere confirmación**

- Dependencia nueva o major (sobre todo nom/toml/chardetng)
- Cambiar `panic`/`profile.release` o runners
- Features de red (CardDAV, watch) — ancla [ADR-0018](./DECISIONS.md) (aceptada); PRs de sync separados de dominio/UI; deps HTTP en el PR de código
- Alterar un ADR aceptado
- Publicar crates.io / tags de release (el humano lanza o confirma)

## 5. Working agreement

- Capas: `domain` puro; sin I/O. `unwrap` solo en tests.
- MSRV 1.80. Workspace: `cargo clippy --workspace -- -D warnings`.
- Fixtures 100 % sintéticos; nunca PII real.
- No mezclar upgrade de parser (nom 8) con features de dominio.
- Hooks: `make hooks` instala pre-commit (fmt + clippy). Documentado en CONTRIBUTING.
- GUI/API (ADR-0015): HTTP inbound solo en `zedazo-api`; cliente CardDAV en `zedazo-carddav`; `zedazo-core` sin Axum/Tokio HTTP ni reqwest.

## 6. Comandos útiles

```bash
make hooks    # .githooks/install.sh
make ci       # fmt-check + clippy + test + check + doc + docs-validate + parity + web-ci
make release  # binario release
cargo llvm-cov --lcov --output-path coverage/lcov.info
```

## 7. Definition of Done

- Criterios de aceptación de la traza cumplidos
- Jobs canónicos `quality`, `test` y `smoke` verdes (`make ci` cubre el mismo conjunto local)
- Docs canónicos actualizados si cambia contrato
- Sin secretos en el diff

## Learned User Preferences

- GUI V1 self-hosted: single-user (sin cuentas, sin colaboración, sin edición manual de contactos); local loopback por defecto y remoto vía ADR-0016 (HTTPS + token).
- Paridad CLI↔GUI = casos de uso funcionales del binario; la CLI sigue siendo la interfaz oficial de automatización/scripting (p. ej. `completion` no requiere pantalla web).
- No mezclar CardDAV u otras features de red con cambios de dominio o UI en la misma unidad de trabajo/PR.
- Identidad GUI «Archivo Vivo»: documental/preciso (no dashboard SaaS genérico); UI en español; temas claro/oscuro/sistema; colores de producción en `oklch()`.
- Wordmark lowercase **`zedazo`** (lockups/pestaña/README H1); prosa «Zedazo»; ids `zedazo` / `ZEDAZO_*` / `X-ZEDAZO-*` (ADR-0014, [`docs/brand.md`](./docs/brand.md)).
- No añadir PWA, notificaciones de job u otras extras de GUI sin ancla en SPECS/ADR.
- P9 fusión: `gh pr merge <PR> --squash --auto` solo si (a) `gh pr diff <PR> --name-only` no toca `.github/**` (incl. `.github/renovate.json`), `AGENTS.md`, `renovate.json`, `release-please-config.json`, `scripts/check-*.sh` ni `scripts/desktop/**` y (b) `gh api repos/Soluciones-Alexendros/zedazo/rules/branches/<base>` trae ci-gate en required_status_checks con `integration_id` 15368 (GitHub Actions). Tras cada push al PR, reevalúa (a); si toca rutas de política, `gh pr merge <PR> --disable-auto`. Falla (a): listo, verde y `policy-exception`; fusiona Alejandro. Falla (b): listo y verde, sin fusionar. Prohibido siempre: merge sin `--auto`, `--admin`, bypass, crear estados o check runs (`…/statuses`, `…/check-runs` o equivalente). plan→main: solo Alejandro (AL-5).
- Features multi-PR: preferir rama de integración (`cursor/…` o `plan/…`) + oleadas Multitask; un solo merge a `main` al cerrar, no PRs parciales a `main` por oleada.
- Destino de prueba del AppImage de escritorio: **Ubuntu 26** (no asumir CachyOS u otras distros).
- No cambiar protección de ramas, rulesets, secretos ni DNS/Vercel salvo petición explícita.
- Renovate es el único bot de dependencias (ADR-0007); no añadir `dependabot.yml`.
- Private vulnerability reporting ya está activado en GitHub; canal documentado en [`SECURITY.md`](./SECURITY.md) (no inventar correo ni reactivarlo).

## Learned Workspace Facts

- Workspace ADR-0015: `crates/zedazo-core`, `crates/zedazo-cli` (binario `zedazo`), `crates/zedazo-api` (Axum, `/api/v1`, SSE; `publish = false`), `crates/zedazo-carddav` (`publish = false`; pull/write/watch RFC 6352, ADR-0018/#48), `apps/web` (Next.js), `apps/desktop` (Tauri v2 / AppImage, ADR-0021).
- ADR-0021 (escritorio): AppImage Linux x86_64, API same-process embebida, auth token loopback (no modelo ADR-0016), GUI estática en el bundle; destino de prueba Ubuntu 26; release con AppImage + `SHA256SUMS` + `build-info.txt`; guía [`docs/desktop.md`](./docs/desktop.md). No confundir con ADR-0020 (flota CI).
- `apps/web` usa `output: "export"`; cabeceras/CSP canónicas en la API; `zedazo-api` puede servir la GUI con `static_dir` / `ZEDAZO_STATIC_DIR` (off por defecto en Docker); remoto sigue Caddy (ADR-0016).
- Dominio de producto ADR-0014: `https://zedazo.alexendros.dev`; landing estática `apps/landing/`; CNAME `zedazo` → host del operador (no Vercel por defecto); guía en `docs/gui/deploy.md`. GUI remota en ese host = `Caddyfile.public` same-origin (ADR-0016), no mezclar con CardDAV/TMview.
- Remoto ADR-0016: `ZEDAZO_AUTH_MODE=token`, cookie `zedazo_auth`, Compose [`deploy/docker-compose.remote.yml`](deploy/docker-compose.remote.yml) + Caddy same-origin; Docker local usa `ZEDAZO_AUTH_ALLOW_DISABLED_NON_LOOPBACK`.
- Jobs de la API aíslan datos por directorio de job; modo local sin red saliente por defecto; resultados GUI/API deben equivaler a CLI sobre los mismos fixtures.
- `make ci` = fmt-check + clippy + test + check + doc + `docs-validate` + `parity` (O10) + `web-ci` (`apps/web`); `docs-validate` incluye HTML/assets de `apps/landing` vía [`scripts/check-landing.py`](./scripts/check-landing.py) y enlaces internos vía [`scripts/check-docs.py`](./scripts/check-docs.py) (con `--self-test`). **No** cubre Compose smoke, E2E web contra API real, jobs de escritorio, SCA/Gitleaks ni la matriz de seguridad: eso vive en `ci-gate` (workflow `ci.yml`).
- O10: harness HTTP en `crates/zedazo-api/tests/equivalence_http.rs` vía `make parity`; matriz en `docs/gui/functional-parity-matrix.md`.
- CI en `ubuntu-latest` (sin runners self-hosted); job `ci-gate` agrega el resto de jobs de [`.github/workflows/ci.yml`](./.github/workflows/ci.yml) como check único de auto-merge; release-please (`bump-minor-pre-major`) + cargo-dist = un release por tag. CodeQL y Scorecard quedan fuera de `ci-gate` a propósito.
- `make web-ci` incluye build de `apps/web` y Playwright e2e/a11y + regresión visual (`e2e/visual.spec.ts`); excluye el spec opt-in `screenshots` (`docs/screenshots/`).
- Canon de flota P0 (`quality` / `test` / `smoke`) **no sustituye** los jobs Rust maduros. Se afirma dentro de `ci-gate` (sin jobs wrapper vacíos):

| Canon | Equivale a (jobs existentes en `ci-gate`) |
| --- | --- |
| `quality` | `fmt` + `clippy` + `docs-validate` |
| `test` | `test` (ya canónico: `cargo test --workspace --all-features`) |
| `smoke` | `health` + `check` (compilación workspace) |

  El resto (`msrv`, `doc`, `parity`, `web`, `deny`, `coverage`, AppImage) sigue siendo la superficie Rust/GUI; no se aplasta. En cada PR/push, gitleaks y SCA viven en `ci.yml` (`gitleaks` / `supply-chain` → reusable). [`.github/workflows/security.yml`](./.github/workflows/security.yml) solo cron + `workflow_dispatch` (misma suite; no duplica el rollup); no reintroducir `audit.yml`. ADR-0020 = alineación de flota (número no reutilizable; escritorio = ADR-0021). ADRs en [`DECISIONS.md`](./DECISIONS.md). Renovate (ADR-0007) en [`.github/renovate.json`](./.github/renovate.json); no hay `dependabot.yml`. Dual license MIT OR Apache-2.0 y [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md) se conservan.
