#!/usr/bin/env bash
# W4-T2: acta de smoke del AppImage en Ubuntu 26.
#
# Ejecuta el smoke autónomo (scripts/desktop/smoke-xvfb.sh) más la prueba
# sin red, y deja evidencia en dist/desktop/SMOKE_UBUNTU26_<sha>.md.
#
# Uso:
#   UBUNTU_OK=1 APPIMAGE=dist/desktop/zedazo-*.AppImage ./scripts/smoke_ubuntu26.sh
#
# Requisitos: Ubuntu >= 26.04 (o UBUNTU_OK=1 en un runner equivalente),
# xvfb, curl, AppImage descargado.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "${UBUNTU_OK:-0}" != "1" ]]; then
  . /etc/os-release
  if [[ "${VERSION_ID:-0}" < "26.04" ]]; then
    echo "error: se requiere Ubuntu >= 26.04 (detectado ${PRETTY_NAME:-?})." >&2
    echo "       Usa UBUNTU_OK=1 solo si el entorno es equivalente." >&2
    exit 1
  fi
fi

APPIMAGE="${APPIMAGE:-}"
if [[ -z "$APPIMAGE" ]]; then
  APPIMAGE="$(find dist/desktop -maxdepth 1 -name 'zedazo-*.AppImage' -type f | sort | head -1 || true)"
fi
if [[ -z "$APPIMAGE" || ! -f "$APPIMAGE" ]]; then
  echo "error: no hay AppImage (pasa APPIMAGE=...)" >&2
  exit 1
fi

SHA="$(sha256sum "$APPIMAGE" | awk '{print $1}')"
SHORT="${SHA:0:12}"
OS_PRETTY="$(. /etc/os-release && echo "${PRETTY_NAME:-unknown}")"
KERNEL="$(uname -r)"
NOW="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

echo "==> Ubuntu 26 smoke: $APPIMAGE ($SHA)"
APPIMAGE="$APPIMAGE" bash scripts/desktop/smoke-xvfb.sh

# Sin red: reejecuta el smoke con el espacio de red aislado (solo loopback).
# Algunos hosts (Ubuntu 26 en CI) restringen user namespaces; en ese caso
# se omite y la cobertura sin red queda en el job `desktop-no-network`.
echo "==> smoke sin red (unshare -rn)"
NET_ISOLATION="PASS"
if command -v unshare >/dev/null 2>&1 && unshare -rn true >/dev/null 2>&1; then
  APPIMAGE="$APPIMAGE" unshare -rn bash scripts/desktop/smoke-xvfb.sh
else
  NET_ISOLATION="SKIP (user namespaces no permitidos; ver desktop-no-network)"
  echo "warn: unshare -rn no disponible en este host; se omite la prueba sin red" >&2
fi

OUT="dist/desktop/SMOKE_UBUNTU26_${SHORT}.md"
mkdir -p dist/desktop
cat >"$OUT" <<EOF
# Smoke AppImage en Ubuntu 26

- Fecha (UTC): ${NOW}
- Host: ${OS_PRETTY}
- Kernel: ${KERNEL}
- AppImage: $(basename "$APPIMAGE")
- SHA-256: ${SHA}
- Resultado: PASS (smoke autónomo)
- Sin red: ${NET_ISOLATION}

## Comprobaciones
- Arranque bajo Xvfb con HOME/XDG limpios.
- \`GET /api/v1/health\` → 200.
- \`GET /api/v1/version\` sin Bearer → 401.
- \`GET /\` → HTML de la GUI (sin stub de desarrollo).
- Repetición bajo \`unshare -rn\` (sin red saliente) cuando el host lo permite.
EOF

echo "OK acta: $OUT"
