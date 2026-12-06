#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
VERSION="$(tr -d ' \n\r' < "$PROJECT_DIR/VERSION")"
APK_SRC="${1:-$PROJECT_DIR/android/app/build/outputs/apk/release/app-release.apk}"
UPDATES_DIR="/home/bin/homeOs/updates"
APK_DST="$UPDATES_DIR/homeOs-$VERSION.apk"
MANIFEST_DST="$UPDATES_DIR/android-manifest.json"

if [ ! -f "$APK_SRC" ]; then
  echo "ERROR: APK not found at $APK_SRC" >&2
  exit 1
fi

VERSION_CODE="$(python3 - "$VERSION" <<'PY'
import re, sys
v = sys.argv[1].strip()
parts = [int(x) for x in re.findall(r'\d+', v)]
while len(parts) < 3:
    parts.append(0)
# 1.26.12 -> 1026012
print(parts[0] * 1_000_000 + parts[1] * 1_000 + parts[2])
PY
)"

mkdir -p "$UPDATES_DIR"
cp -f "$APK_SRC" "$APK_DST.tmp"
mv -f "$APK_DST.tmp" "$APK_DST"

SHA256="$(sha256sum "$APK_DST" | awk '{print $1}')"
SIZE="$(stat -c '%s' "$APK_DST")"

cat > "$MANIFEST_DST.tmp" <<EOF
{
  "version": "$VERSION",
  "version_code": $VERSION_CODE,
  "download_url": "/api/update/apk?version=$VERSION",
  "size": $SIZE,
  "sha256": "$SHA256"
}
EOF
mv -f "$MANIFEST_DST.tmp" "$MANIFEST_DST"

echo "Synced APK repository: $APK_DST (size=$SIZE, sha256=$SHA256, version_code=$VERSION_CODE)"
curl -fsS --noproxy '*' "http://127.0.0.1:18610/api/update/manifest/android"
echo ""
