#!/usr/bin/env bash
# Dependencias de sistema para SMOKE del AppImage en Ubuntu 26 (resolute).
#
# Ubuntu 26 renombró varios paquetes (transición t64) y no publica
# `webkit2gtk-driver` (solo lo necesita E2E con tauri-driver, que sigue en
# ubuntu-22.04). Instalamos solo paquetes disponibles, sin fallar por
# nombres ausentes, y dejamos el diagnóstico al smoke.
set -euo pipefail

sudo apt-get update

BASE=(curl file desktop-file-utils squashfs-tools xvfb xauth ripgrep jq)

# Candidatos por nombre (se instalan solo los que existan en el índice).
CANDIDATES=(
  libwebkit2gtk-4.1-0
  libwebkit2gtk-4.1-dev
  libwebkitgtk-6.0-4
  libgtk-3-0t64
  libgtk-3-0
  libayatana-appindicator3-1
  librsvg2-2
  libfuse2t64
  libfuse2
)

PKGS=("${BASE[@]}")
for p in "${CANDIDATES[@]}"; do
  if apt-cache show "$p" >/dev/null 2>&1; then
    PKGS+=("$p")
  else
    echo "==> omitido (no disponible): $p"
  fi
done

sudo apt-get install -y "${PKGS[@]}"

echo "==> paquetes instalados: ${PKGS[*]}"
