#!/usr/bin/env bash
# Inicia la aplicación de escritorio con Vite + Tauri.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$PATH"

exec npm run tauri dev
