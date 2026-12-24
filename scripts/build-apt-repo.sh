#!/usr/bin/env bash
set -euo pipefail

# Builds a GPG-signed APT repository tree inside OUT_DIR from deb files in DEB_DIR.
# Required env: APT_GPG_KEY_ID (fingerprint or key ID imported into gpg keyring).
# Optional env: REPO_URL (default: https://ariajsarkar.github.io/winpop)

DEB_DIR="${1:?Usage: build-apt-repo.sh <deb-dir> <out-dir>}"
OUT_DIR="${2:?Usage: build-apt-repo.sh <deb-dir> <out-dir>}"
KEY_ID="${APT_GPG_KEY_ID:?APT_GPG_KEY_ID is required}"
REPO_URL="${REPO_URL:-https://ariajsarkar.github.io/winpop}"
DIST_DIR="$OUT_DIR/dists/stable"
COMP_DIR="$DIST_DIR/main/binary-amd64"
POOL_DIR="$OUT_DIR/pool/main"

rm -rf "$OUT_DIR"
mkdir -p "$COMP_DIR" "$POOL_DIR"

shopt -s nullglob
debs=("$DEB_DIR"/*.deb)
if [ "${#debs[@]}" -eq 0 ]; then
  echo "::error::No .deb files found in $DEB_DIR" >&2
  exit 1
fi
for deb in "${debs[@]}"; do
  cp -f "$deb" "$POOL_DIR/"
done

(
  cd "$OUT_DIR"
  dpkg-scanpackages --arch amd64 pool/main > dists/stable/main/binary-amd64/Packages
  gzip -9 -c dists/stable/main/binary-amd64/Packages > dists/stable/main/binary-amd64/Packages.gz
  apt-ftparchive \
    -o APT::FTPArchive::Release::Origin="WinPop" \
    -o APT::FTPArchive::Release::Label="WinPop" \
    -o APT::FTPArchive::Release::Suite="stable" \
    -o APT::FTPArchive::Release::Codename="stable" \
    -o APT::FTPArchive::Release::Architectures="amd64" \
    -o APT::FTPArchive::Release::Components="main" \
    -o APT::FTPArchive::Release::Description="WinPop signed APT repository (Task Manager & Updates)" \
    release dists/stable > dists/stable/Release
)

GPG_OPTS=(--batch --yes --pinentry-mode loopback)
if [ -n "${APT_GPG_PASSPHRASE:-}" ]; then
  GPG_OPTS+=(--passphrase "$APT_GPG_PASSPHRASE")
fi

gpg "${GPG_OPTS[@]}" --local-user "$KEY_ID" --armor --detach-sign --output "$DIST_DIR/Release.gpg" "$DIST_DIR/Release"
gpg "${GPG_OPTS[@]}" --local-user "$KEY_ID" --clearsign --output "$DIST_DIR/InRelease" "$DIST_DIR/Release"
gpg --batch --yes --export "$KEY_ID" > "$OUT_DIR/winpop.gpg"
gpg --batch --yes --armor --export "$KEY_ID" > "$OUT_DIR/winpop.asc"

cat > "$OUT_DIR/index.html" <<EOF
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>WinPop APT Repository</title>
  <style>
    body { font-family: system-ui, sans-serif; max-width: 720px; margin: 3rem auto; padding: 0 1.25rem; background: #14161a; color: #f3f4f6; line-height: 1.55; }
    pre { background: #1e2229; border: 1px solid #303642; border-radius: 10px; padding: 1rem; overflow-x: auto; font-size: 0.9rem; }
    a { color: #60cdff; }
  </style>
</head>
<body>
  <h1>WinPop APT Repository</h1>
  <p>Install and update <strong>Task Manager</strong> (<code>winpop-taskmgr</code>) or <strong>Updates</strong> (<code>winpop-updates</code>) via <code>apt</code> on Pop!_OS / Ubuntu 24.04–26.04 (<code>amd64</code>).</p>
  <p><strong>1. Add the repository once:</strong></p>
  <pre>curl -fsSL ${REPO_URL}/winpop.gpg | sudo tee /etc/apt/keyrings/winpop.gpg &gt; /dev/null
echo "deb [signed-by=/etc/apt/keyrings/winpop.gpg arch=amd64] ${REPO_URL} stable main" | sudo tee /etc/apt/sources.list.d/winpop.list &gt; /dev/null
sudo apt update</pre>
  <p><strong>2. Install Task Manager:</strong></p>
  <pre>sudo apt install winpop-taskmgr</pre>
  <p><strong>Or install Updates:</strong></p>
  <pre>sudo apt install winpop-updates</pre>
  <p>Source &amp; releases: <a href="https://github.com/AriajSarkar/winpop">github.com/AriajSarkar/winpop</a></p>
</body>
</html>
EOF

echo "==> Built signed APT repository in $OUT_DIR:"
ls -lh "$OUT_DIR" "$POOL_DIR" "$COMP_DIR"
