#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BUNDLE_SRC="$ROOT_DIR/target/release/bundle"
OUT_BUNDLES="$ROOT_DIR/out/release/bundles"
BUNDLES="${1:-deb,appimage}"
APP="${2:-task-manager}"

case "$APP" in
  task-manager)
    APP_DIR="$ROOT_DIR/apps/winpop-taskmgr"
    DISPLAY_NAME="WinPop Task Manager"
    PRODUCT_NAME="Task Manager"
    PKG_SLUG="task-manager"
    ;;
  updates)
    APP_DIR="$ROOT_DIR/apps/winpop-updater"
    DISPLAY_NAME="WinPop Updates"
    PRODUCT_NAME="Updates"
    PKG_SLUG="updates"
    ;;
  *)
    echo "::error::Unknown app '$APP' (expected task-manager or updates)" >&2
    exit 1
    ;;
esac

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

echo "==> Building $DISPLAY_NAME v$VERSION ($BUNDLES)"
(cd "$APP_DIR" && bun run tauri build --bundles "$BUNDLES")

mkdir -p "$OUT_BUNDLES"

copy_signed_bundle() {
  local src="$1"
  local ext="$2"
  local dest_name=""
  case "$ext" in
    deb) dest_name="${PKG_SLUG}_${VERSION}_amd64.deb" ;;
    AppImage) dest_name="${PKG_SLUG}-${VERSION}-linux-x86_64.AppImage" ;;
    *) dest_name="$(basename "$src" | tr ' ' '-')" ;;
  esac
  cp -f "$src" "$OUT_BUNDLES/$dest_name"
  if [ -f "${src}.sig" ]; then
    cp -f "${src}.sig" "$OUT_BUNDLES/${dest_name}.sig"
  fi
}

shopt -s nullglob
for file in "$BUNDLE_SRC"/deb/"${PRODUCT_NAME}_${VERSION}"*.deb; do
  copy_signed_bundle "$file" "deb"
done
for file in "$BUNDLE_SRC"/appimage/"${PRODUCT_NAME}_${VERSION}"*.AppImage; do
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
