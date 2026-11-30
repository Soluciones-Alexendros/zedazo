---
version: "0.3.3"
date: "2026-10-16"
status: "Activo"
canonical: true
supersedes: "v0.3.2"
---

# ROADMAP.md

### Propósito de este documento

- **Objetivos:** Hitos, criterios de salida y traza a SPECS/DECISIONS.
- **Estructura:** Propósito → reglas → estado actual → hitos.
- **Contenido a integrar según contexto:** No adelantes features de red o GUI sin ancla. No copies un roadmap de landing/SaaS.

**Versión:** 0.3.3  
**Fecha:** 2026-10-16  
**Canónico:** este archivo. [`docs/tasks.md`](docs/tasks.md) redirige aquí.

---

## Reglas

- Cada hito referencia requisitos de [SPECS.md](./SPECS.md).
- Desviaciones relevantes → [DECISIONS.md](./DECISIONS.md).
- Trabajo de features en PRs pequeños; CI verde antes de pedir merge.
- Estimación relativa: S / M / L.

## Estado actual

| Dimensión | Estado |
|-----------|--------|
| Versión publicada | Tag **v0.6.4**; workspace **0.6.4**; GUI ADR-0015 + remoto ADR-0016; escritorio AppImage ADR-0021 (smoke automatizado en `ubuntu-26.04`, job `desktop-smoke-ubuntu26`) |
| Tests | core + I4–I6; parity O10; `auth_http` + matriz seguridad; retención/reinicio; fiabilidad (fallos disco, corrupción cola borrados, config inválida); corpus 10k (40k en release); redacción PII; `Cache-Control`; uploads fragmentados; web `pnpm test` + Playwright; CardDAV mocks CLI |
| CI | `ubuntu-latest`; `make ci` + jobs Compose smoke / E2E API real; Renovate |
| GUI/API | Same-origin Docker (Caddy); local + remoto single-user (O11) |
| Branch protection | Activa en `main` (hueco Web/Parity/Deny: [`docs/validation/branch-protection-gap.md`](docs/validation/branch-protection-gap.md)) |
| Dominio producto | Landing `apps/landing` + guía DNS (#50); CNAME a rellenar por el operador |
| Cierre operativo | Acta histórica [`docs/validation/acta-cierre-operativo.md`](docs/validation/acta-cierre-operativo.md); cierre fiabilidad/privacidad: [`docs/operational/closing-act-301c25c1.md`](docs/operational/closing-act-301c25c1.md) |
| Backlog trazable | TMview residual #49; OTel post-v1.0; CardDAV CLI cerrado en ADR-0018/#48 (sin GUI/API CardDAV) |

## Hitos

### v0.1.1 — Metadata y robustez — S

**Criterio de salida:**
- [x] `repository`/`homepage` y badges → org `Soluciones-Alexendros`
- [x] Sin `unwrap` panic-prone en `domain/` (C-01, C-02)
- [x] Tag `v0.1.1` + crates.io; aviso rename en **0.1.2** → `zedazo` (sin yank)

### v0.2.0 — Rename a Zedazo (migración + base phase4/5 ya en main) — M

**Criterio de salida:**
- [x] Crate/binario `zedazo`; repo `Soluciones-Alexendros/zedazo`
- [x] Props `X-ZEDAZO-*`, TOML `[zedazo]` (+ alias `[cribado]`), JSON `zedazo_result`
- [x] ADR-0014; CHANGELOG con tabla de migración
- [x] Subcomando `cribar` sin cambio (verbo de dominio)
- [x] `make ci` verde; docs canónicos alineados
- [x] Campo ADR + taxonomía N3 / tipos T4 (#28)
- [x] Pipeline + config TOML enriquecida (#29)
- [x] Tag `v0.2.0` + crates.io `zedazo`

**Fuera de alcance v0.2.0:** CardDAV, marca registrada, dominio de pago.

### v0.3.0 — Calidad y robustez — L

**Criterio de salida:**
- [x] Reglas C1, C5, C7, E4, E6 con tests (`screening.rs` 272–465 + tests 628–678, #21)
- [x] `domain::verification` aplica I1–I7 en pipeline (`verify` pre + `verify_post` post-escritura I4/I5/I6 en `cribar.rs:258`)
- [x] Documentación canónica raíz alineada (SPECS/ROADMAP/DECISIONS/AGENTS → 0.3.0 2026-09-02)
- [x] Issues #21/#25/#26/#27/#35 documentados para cierre en PR 0.3.0; cierre GitHub formal en chore/close-backlog-issues (2026-09-09)

**Fuera de alcance v0.3.0:** CardDAV, watch mode, GUI (GUI abierta en v0.5.0 vía ADR-0015).

### v0.4.0 — Integraciones — L

*(antes numerado v0.3.0)*

- CardDAV sync, watch mode, filtros por categoría
- Precondición: **[ADR-0018](./DECISIONS.md)** (aceptada 2026-09-11) — red/proveedor **antes** de código ([#48](https://github.com/Soluciones-Alexendros/zedazo/issues/48))
- [x] Primer slice: crate `zedazo-carddav` (`publish = false`); CLI `zedazo carddav list|pull`; RFC 6352 + Basic/app-password; una cuenta; HTTPS TLS 1.2+; ver [docs/carddav.md](./docs/carddav.md)
- [x] Write opt-in (PUT/DELETE, If-Match/ETag; HTTP 412 = conflicto; `--confirm`)
- [x] Watch mode (polling CTag / sync-token; sin auto-sync al arrancar)
- [x] Filtros por categoría N1/N2 client-side sobre el set sincronizado
- Fuera de v0.4.0: OAuth Google / People API, proveedor Proton de primera clase (Proton no expone CardDAV nativo; sigue export VCF)
- OTel permanece post-v1.0 (ADR-0017)

### v0.5.0 — Web self-hosted (GUI + API) — L

- [x] Workspace `zedazo-core` / `zedazo-cli` / `zedazo-api` (ADR-0015)
- [x] API HTTP `/api/v1` (Axum): jobs, uploads, SSE, artefactos
- [x] Frontend Next.js `apps/web`: paridad funcional con CLI (excluye `completions`)
- [x] Modo local single-user; storage efímero FS+manifest; sin telemetría remota por defecto
- [x] Matriz de paridad + tests de equivalencia CLI↔API sobre fixtures (`make parity`)
- [x] Docs: [docs/gui/](./docs/gui/), [docs/api/openapi.yaml](./docs/api/openapi.yaml)

**Criterio de salida:** criterios V1 local en ADR-0015 / plan GUI; `make ci` verde incluyendo contrato API y O10. Tag/release a confirmación humana.

### v0.5.1 — Hardening remoto self-hosted (ADR-0016) — M

- [x] Auth `token` / `disabled` fail-closed; login/logout cookie; Bearer
- [x] CORS acotado en modo token; health público
- [x] Compose remoto + Caddy same-origin/SSE; `.env.example`
- [x] GUI: pantalla de acceso; `credentials` + EventSource `withCredentials`
- [x] Docs: threat-model, deploy (este host → miniPC / túnel / Let's Encrypt)
- [x] Tests auth + `make ci` (O10 intacto)

**Criterio de salida:** O11; despliegue remoto usable sin publicar API/web directamente; CI verde. Tag `v0.5.1` creado (estado de assets en docs de validación); republicación crates.io / assets a confirmación humana tras gates de `release.yml`.

**Nota (v0.5.x, docs):** modernización del design system de la GUI (OKLCH tokenizado → GUI profesional) — plan en [`docs/gui/design-system-plan.md`](./docs/gui/design-system-plan.md) **ejecutado** 2026-09-12, epic [#59](https://github.com/Soluciones-Alexendros/zedazo/issues/59). Fases 1–4 aterrizadas (pipeline DTCG + átomos + pantallas `--zed-*` + catálogo `/documentacion/ds` + axe/visual en CI), **separada** de CardDAV ([#48](https://github.com/Soluciones-Alexendros/zedazo/issues/48)).

### v0.6.0 — Escritorio AppImage (ADR-0021) — L

- Precondición: **[ADR-0021](./DECISIONS.md)** (aceptada 2026-10-25) — Tauri + API same-process; sin Node/Caddy/Electron/sidecar en el AppImage
- [x] AppImage Linux; smoke automatizado en **Ubuntu 26** (job `desktop-smoke-ubuntu26`; build en `ubuntu-22.04`)
- [ ] GUI estática embebida + `zedazo-api` `serve` en el mismo proceso (`127.0.0.1:0`); token de sesión loopback
- [ ] Flujo operador: `sample.vcf` sintético + invariante **I7** (no sobrescribir origen) vía GUI/escritorio
- [ ] Config XDG; docs de uso escritorio; ejemplos/fixtures sintéticos alineados
- [ ] CI: build AppImage + smoke; artefactos al draft de release (sin publicar crates.io desde este hito)

**Criterio de salida:** ADR-0021 cumplido en código; AppImage usable en Ubuntu 26 con el flujo sample+I7; `make ci` / gates de escritorio verdes; tag/draft `v0.6.0` a confirmación humana (no publicación automática).

**Fuera de alcance v0.6.0:** updater Tauri; multi-usuario; CardDAV en GUI; cambiar auth remoto ADR-0016; macOS/Windows nativos (siguen cargo-dist / post-v1.0).

### Ops — dominio de producto (`zedazo.alexendros.dev`) — S

- [x] Landing estática [`apps/landing/`](apps/landing/index.html) (ficha pública, no GUI)
- [x] Guía DNS CNAME + Caddy Let's Encrypt en [`docs/gui/deploy.md`](docs/gui/deploy.md) (#50)
- CNAME en zona `alexendros.dev`: lo crea el operador (`zedazo` → host real; placeholder `<HOST_DESTINO>`)

**Fuera de alcance de esta unidad:** CardDAV (#48), GUI en el mismo hostname (sigue ADR-0016 / `Caddyfile.public`).

### Ops — wordmark + TMview (#49) — S

- [x] Wordmark lowercase `zedazo` (landing, GUI chrome, README H1); convención en [`docs/brand.md`](./docs/brand.md)
- [x] Pesquisa documental TMview/EUIPO clases 9 y 42 (sin coincidencia exacta en índices públicos)
- Checklist humano residual: TMview oficial + similitud (p. ej. ZEZARO 009317348) + decisión de presentar EUTM/OEPM (no es código)

**Fuera de alcance de esta unidad:** CardDAV (#48), DNS (#50), presentación de marca ante EUIPO/OEPM.

### v1.0.0 — Producción — L

- API de crate estable (semver estricto del core/CLI)
- Benchmarks (criterion) — benches `parse_vcf` / `dedup` en `zedazo-core` (auditoría 2026); presupuesto CI / tendencia sigue en este hito
- Cross-compile macOS/Windows — artefactos vía **cargo-dist** (ADR-0012); validar releases reales en el hito
- Corpus de regresión >10k contactos
- GUI/API maduras (post-v0.5.0) opcionales en distribución Docker

### Post-v1.0 — Observabilidad (aplazado)

- OpenTelemetry / OTLP opt-in — **ADR-0017** (sin deps hasta entonces; ver [docs/otel.md](./docs/otel.md))

## Dependencias congeladas (ver DECISIONS)

- `nom` < 8, `toml` < 1, `chardetng` < 1 (Renovate `allowedVersions`)
- `encoding_rs` < 0.8.40 y `uuid` < 1.27.0: declaran `rust-version` 1.88/1.89 y rompen
  la imagen `rust:1.85-bookworm` de `deploy/Dockerfile.api` (ADR-0022).
- `tempfile` < 3.20; `dtolnay/rust-toolchain` < 1.100.
- `lockFileMaintenance` de Renovate desactivado **solo para cargo**: refresca el lock
  saltándose los `allowedVersions` y es lo que rompió Compose smoke en #114.

## Deuda de mantenimiento registrada

- **`chrono` unmaintained** (RUSTSEC-2026-0543): `zedazo-api` migró a `jiff` (ADR-0022);
  el `chrono` restante es transitivo de Tauri (`serde_with` → `tauri-utils`) y se
  resuelve al subir Tauri. Mientras exista, `osv-scanner.toml` lo silencia con motivo
  y fecha de revisión (primer trimestre tras v0.7).
- **`rustix` unsound** (RUSTSEC-2026-0486): **resuelto** subiendo a 1.1.6 (parche del
  advisory), transitivo de `tempfile`.
