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
    PKG_SLUG="winpop-taskmgr"
    LEGACY_PKG="task-manager"
    ;;
  updates)
    APP_DIR="$ROOT_DIR/apps/winpop-updater"
    DISPLAY_NAME="WinPop Updates"
    PRODUCT_NAME="Updates"
    PKG_SLUG="winpop-updates"
    LEGACY_PKG="updates"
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

# Repack Debian control metadata so APT package names are conflict-free
# (winpop-taskmgr / winpop-updates) while keeping desktop Name=Task Manager / Updates.
repack_and_sign_deb() {
  local src="$1"
  local dest="$2"
  local work
  work="$(mktemp -d)"

  dpkg-deb -R "$src" "$work/pkg"
  local ctrl="$work/pkg/DEBIAN/control"
  grep -Ev '^(Package|Provides|Replaces|Conflicts):' "$ctrl" > "$ctrl.tmp"
  {
    echo "Package: $PKG_SLUG"
    cat "$ctrl.tmp"
    echo "Provides: $LEGACY_PKG"
    echo "Replaces: $LEGACY_PKG"
    echo "Conflicts: $LEGACY_PKG"
  } > "$ctrl"
  rm -f "$ctrl.tmp"

  rm -f "$dest" "${dest}.sig"
  dpkg-deb --root-owner-group --build "$work/pkg" "$dest"
  rm -rf "$work"
  local sign_args=(--app-version "$VERSION")
  if [ -n "${TAURI_SIGNING_PRIVATE_KEY_PATH:-}" ]; then
    sign_args+=(--private-key-path "$TAURI_SIGNING_PRIVATE_KEY_PATH")
  fi
  (cd "$APP_DIR" && bun run tauri signer sign "${sign_args[@]}" "$dest")
}

copy_signed_bundle() {
  local src="$1"
  local ext="$2"
  case "$ext" in
    deb)
      repack_and_sign_deb "$src" "$OUT_BUNDLES/${PKG_SLUG}_${VERSION}_amd64.deb"
      ;;
    AppImage)
      local dest_name="${PKG_SLUG}-${VERSION}-linux-x86_64.AppImage"
      cp -f "$src" "$OUT_BUNDLES/$dest_name"
      if [ -f "${src}.sig" ]; then
        cp -f "${src}.sig" "$OUT_BUNDLES/${dest_name}.sig"
      fi
      ;;
    *)
      local dest_name
      dest_name="$(basename "$src" | tr ' ' '-')"
      cp -f "$src" "$OUT_BUNDLES/$dest_name"
      if [ -f "${src}.sig" ]; then
        cp -f "${src}.sig" "$OUT_BUNDLES/${dest_name}.sig"
      fi
      ;;
  esac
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
