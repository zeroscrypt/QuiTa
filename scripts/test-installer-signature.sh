#!/usr/bin/env bash
# Exercise the installer decoder with a disposable Tauri signing key.
set -euo pipefail
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
ASSET_NAME=fixture
printf 'test' > "$TMP_DIR/$ASSET_NAME"
pnpm tauri signer generate --ci -p '' -w "$TMP_DIR/key" >/dev/null
pnpm tauri signer sign -f "$TMP_DIR/key" -p '' "$TMP_DIR/$ASSET_NAME" >/dev/null
sed -n '/^    base64 -d </,/invalid Tauri signature encoding/p' scripts/install.sh > "$TMP_DIR/decode.sh"
die() { exit 1; }
source "$TMP_DIR/decode.sh"
grep -q '^untrusted comment:' "$TMP_DIR/decoded.minisig"
grep -q '^trusted comment:' "$TMP_DIR/decoded.minisig"
if command -v minisign >/dev/null; then
  base64 -d < "$TMP_DIR/key.pub" > "$TMP_DIR/pub"
  minisign -V -q -p "$TMP_DIR/pub" -m "$TMP_DIR/$ASSET_NAME" -x "$TMP_DIR/decoded.minisig"
fi
if command -v pwsh >/dev/null; then
  export TMP_DIR
  cat > "$TMP_DIR/decode.ps1" <<'PS'
$ErrorActionPreference = 'Stop'
$tmp = $env:TMP_DIR
$sigFile = Join-Path $tmp 'fixture.sig'
PS
  sed -n '/^      \$decoded = /,/WriteAllBytes(\$decoded/p' scripts/install.ps1 >> "$TMP_DIR/decode.ps1"
  mv "$TMP_DIR/decoded.minisig" "$TMP_DIR/expected"
  pwsh -NoProfile -File "$TMP_DIR/decode.ps1"
  cmp "$TMP_DIR/expected" "$TMP_DIR/decoded.minisig"
fi
