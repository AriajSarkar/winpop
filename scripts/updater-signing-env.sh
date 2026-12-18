#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"

if [ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  echo "==> Tauri updater signing key loaded from TAURI_SIGNING_PRIVATE_KEY"
  return 0 2>/dev/null || exit 0
fi

if [ -n "${TAURI_SIGNING_PRIVATE_KEY_PATH:-}" ]; then
  export TAURI_SIGNING_PRIVATE_KEY="$TAURI_SIGNING_PRIVATE_KEY_PATH"
  echo "==> Tauri updater signing key loaded from TAURI_SIGNING_PRIVATE_KEY_PATH"
  return 0 2>/dev/null || exit 0
fi

if [ "${ALLOW_THROWAWAY_SIGNING_KEY:-0}" = "1" ]; then
  TEMP_DIR="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/winpop-updater-signing"
  TEMP_KEY="$TEMP_DIR/throwaway-updater.key"
  mkdir -p "$TEMP_DIR"
  if [ ! -f "$TEMP_KEY" ]; then
    (cd "$ROOT_DIR/apps/winpop-taskmgr" && bun run tauri signer generate --ci -w "$TEMP_KEY" >/dev/null)
  fi
  export TAURI_SIGNING_PRIVATE_KEY="$TEMP_KEY"
  export TAURI_SIGNING_PRIVATE_KEY_PATH="$TEMP_KEY"
  echo "==> Using throwaway updater signing key for non-release build check"
  return 0 2>/dev/null || exit 0
fi

echo "::error::TAURI_SIGNING_PRIVATE_KEY or TAURI_SIGNING_PRIVATE_KEY_PATH must be set for signed builds." >&2
return 1 2>/dev/null || exit 1
