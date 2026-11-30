#!/bin/sh
# install.sh — pasang bersih2 dari GitHub Release ke /usr/local/bin.
# Usage: curl -fsSL https://raw.githubusercontent.com/rcdevgames/bersih2/main/install.sh | sh
set -eu

REPO="${BERSIH2_REPO:-rcdevgames/bersih2}"
BIN="bersih2"
DEST="/usr/local/bin"
TAG="${BERSIH2_TAG:-latest}"

echo "==> ambil info release $REPO ($TAG)"
if [ "$TAG" = "latest" ]; then
  API="https://api.github.com/repos/$REPO/releases/latest"
else
  API="https://api.github.com/repos/$REPO/releases/tags/$TAG"
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# minta aset binary linux-amd64 + checksum
JSON=$(curl -fsSL "$API")
URL=$(printf '%s' "$JSON" | grep -o '"browser_download_url": *"[^"]*'"$BIN"'-linux-amd64[^"]*"' | cut -d'"' -f4 | head -1)
SUM_URL=$(printf '%s' "$JSON" | grep -o '"browser_download_url": *"[^"]*checksums[^"]*"' | cut -d'"' -f4 | head -1)

if [ -z "$URL" ]; then
  echo "release binary nggak ketemu — cek TAG/repo" >&2
  exit 1
fi

echo "==> download $URL"
curl -fsSL "$URL" -o "$TMP/$BIN"
if [ -n "$SUM_URL" ]; then
  curl -fsSL "$SUM_URL" -o "$TMP/checksums"
  EXPECT=$(grep "$BIN-linux-amd64" "$TMP/checksums" | awk '{print $1}')
  ACTUAL=$(sha256sum "$TMP/$BIN" | awk '{print $1}')
  [ "$EXPECT" = "$ACTUAL" ] || { echo "checksum gagal" >&2; exit 1; }
  echo "==> checksum OK"
fi

chmod +x "$TMP/$BIN"
if [ -w "$DEST" ]; then
  mv "$TMP/$BIN" "$DEST/$BIN"
else
  sudo install -m 755 "$TMP/$BIN" "$DEST/$BIN"
fi
echo "==> terpasang: $DEST/$BIN"
"$DEST/$BIN" --help 2>/dev/null || true
