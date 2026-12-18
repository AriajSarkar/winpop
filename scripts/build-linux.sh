#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT_DIR/apps/winpop-taskmgr"
BUNDLE_SRC="$ROOT_DIR/target/release/bundle"
OUT_BUNDLES="$ROOT_DIR/out/release/bundles"
BUNDLES="${1:-deb,appimage}"

cd "$ROOT_DIR"

VERSION="$(jq -r '.version' "$APP_DIR/src-tauri/tauri.conf.json")"
PKG_VERSION="$(jq -r '.version' "$APP_DIR/package.json")"
if [ "$VERSION" != "$PKG_VERSION" ]; then
  echo "::error::Version mismatch: tauri.conf.json ($VERSION) != package.json ($PKG_VERSION)" >&2
  exit 1
fi

export ROOT_DIR
# shellcheck source=scripts/updater-signing-env.sh
source "$ROOT_DIR/scripts/updater-signing-env.sh"

export APPIMAGE_EXTRACT_AND_RUN=1
# Avoid linuxdeploy's bundled strip failing on modern ELF sections (.relr.dyn).
export NO_STRIP="${NO_STRIP:-true}"
if [ -z "${LDAI_RUNTIME_FILE:-}" ] && [ -f "$HOME/.cache/tauri/runtime-x86_64" ]; then
  export LDAI_RUNTIME_FILE="$HOME/.cache/tauri/runtime-x86_64"
fi

echo "==> Building WinPop Task Manager v$VERSION ($BUNDLES)"
(cd "$APP_DIR" && bun run tauri build --bundles "$BUNDLES")

mkdir -p "$OUT_BUNDLES"

copy_signed_bundle() {
  local src="$1"
  local ext="$2"
  local dest_name=""
  case "$ext" in
    deb) dest_name="winpop-taskmgr_${VERSION}_amd64.deb" ;;
    AppImage) dest_name="winpop-taskmgr-${VERSION}-linux-x86_64.AppImage" ;;
    *) dest_name="$(basename "$src" | tr ' ' '-')" ;;
  esac
  cp -f "$src" "$OUT_BUNDLES/$dest_name"
  if [ -f "${src}.sig" ]; then
    cp -f "${src}.sig" "$OUT_BUNDLES/${dest_name}.sig"
  fi
}

shopt -s globstar nullglob
for file in "$BUNDLE_SRC"/deb/*.deb; do
  copy_signed_bundle "$file" "deb"
done
for file in "$BUNDLE_SRC"/appimage/*.AppImage; do
  copy_signed_bundle "$file" "AppImage"
done

(
  cd "$OUT_BUNDLES"
  shopt -s nullglob
  targets=(*.deb *.AppImage *.tar.gz *.sig)
  if [ "${#targets[@]}" -gt 0 ]; then
    sha256sum "${targets[@]}" > SHA256SUMS
  fi
)

echo "==> Staged Linux updater bundles in out/release/bundles:"
ls -lh "$OUT_BUNDLES"
