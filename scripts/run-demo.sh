#!/usr/bin/env bash
# Opens a development build over a fictional home. Never touches the real one.
# Usage: run-demo.sh [FOLDER]. Without a folder it makes a temporary one.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ -n "${1:-}" ]]; then
  BACKUP_HOME="$(cd "$1" && pwd)"
else
  BACKUP_HOME="$(mktemp -d)/home"
  "$ROOT_DIR/scripts/demo-home.sh" "$BACKUP_HOME"
fi
export BACKUP_HOME
if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
cd "$ROOT_DIR"
npm run tauri dev -- --config src-tauri/tauri.dev.conf.json
