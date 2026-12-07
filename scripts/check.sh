#!/usr/bin/env bash
# Comprobaciones de la Fase 1. Uso: ./scripts/check.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="$HOME/.cargo/bin:$PATH"

echo "== cargo fmt --check =="
cargo fmt --all -- --check

echo "== cargo check --workspace =="
cargo check --workspace

echo "== cargo test --workspace =="
cargo test --workspace

echo "== npm install =="
npm install --no-audit --no-fund

echo "== npm run build =="
npm run build

echo "OK: comprobaciones de Fase 1 completadas."
