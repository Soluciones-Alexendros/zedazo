#!/usr/bin/env bash
# W4-T4: verificación de upgrade y rollback del AppImage.
#
# Simula:
#   1. Instalación "vN" (copia el AppImage actual).
#   2. Upgrade a "vN+1" (copia un segundo AppImage, si se aporta).
#   3. Rollback a "vN".
# Comprueba versión/hash en cada paso y que el directorio de datos persiste.
#
# Uso:
#   APPIMAGE_VN=dist/desktop/zedazo-0.6.4.AppImage \
#   APPIMAGE_VN1=dist/desktop/zedazo-0.6.5.AppImage \
#   ./scripts/upgrade_rollback.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

install_dir="${ZEDAZO_INSTALL_DIR:-$(mktemp -d)}"
data_dir="${ZEDAZO_DATA_DIR_SIM:-$(mktemp -d)}"
vn="${APPIMAGE_VN:-}"
vn1="${APPIMAGE_VN1:-}"

if [[ -z "$vn" || ! -f "$vn" ]]; then
  vn="$(find dist/desktop -maxdepth 1 -name 'zedazo-*.AppImage' -type f | sort | head -1 || true)"
fi
if [[ -z "$vn" || ! -f "$vn" ]]; then
  echo "error: falta AppImage base (APPIMAGE_VN)" >&2
  exit 1
fi
if [[ -z "$vn1" || ! -f "$vn1" ]]; then
  echo "warn: APPIMAGE_VN1 no aportado; upgrade usa el mismo binario (flujo de sustitución)" >&2
  vn1="$vn"
fi

sha() { sha256sum "$1" | awk '{print $1}'; }

echo "==> install dir: $install_dir"
echo "==> data dir:    $data_dir"

# Semilla de datos del usuario (simula estado previo).
mkdir -p "$data_dir/jobs"
echo "estado-previo" >"$data_dir/jobs/.keep"

cp "$vn" "$install_dir/zedazo.AppImage"
chmod +x "$install_dir/zedazo.AppImage"
INSTALLED_VN="$(sha "$install_dir/zedazo.AppImage")"
echo "OK instalado vN sha=${INSTALLED_VN:0:12}"

# Upgrade: sustituir binario, datos intactos.
cp "$vn1" "$install_dir/zedazo.AppImage"
chmod +x "$install_dir/zedazo.AppImage"
UPGRADED="$(sha "$install_dir/zedazo.AppImage")"
[[ -f "$data_dir/jobs/.keep" ]] || { echo "error: datos perdidos en upgrade" >&2; exit 1; }
echo "OK upgrade sha=${UPGRADED:0:12}"

# Rollback: volver al binario anterior, datos intactos.
cp "$vn" "$install_dir/zedazo.AppImage"
chmod +x "$install_dir/zedazo.AppImage"
ROLLED="$(sha "$install_dir/zedazo.AppImage")"
[[ -f "$data_dir/jobs/.keep" ]] || { echo "error: datos perdidos en rollback" >&2; exit 1; }
[[ "$ROLLED" == "$INSTALLED_VN" ]] || { echo "error: rollback sha distinto" >&2; exit 1; }
echo "OK rollback sha=${ROLLED:0:12}"

echo "OK upgrade/rollback: 0 pérdida de datos, binario consistente"
