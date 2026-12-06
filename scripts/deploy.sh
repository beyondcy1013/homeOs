#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
RUNTIME_DIR="/home/bin/homeOs"
BIN_SRC="$PROJECT_DIR/target/release/homeos"
BIN_DST="$RUNTIME_DIR/homeos"
SERVICE_NAME="homeos.service"
SERVICE_FILE="/etc/systemd/system/$SERVICE_NAME"
VERSION="$(tr -d ' \n\r' < "$PROJECT_DIR/VERSION")"

if [ ! -f "$BIN_SRC" ]; then
  echo "ERROR: release binary not found at $BIN_SRC" >&2
  exit 1
fi

mkdir -p "$RUNTIME_DIR/data" "$RUNTIME_DIR/updates"

if [ -f "$BIN_DST" ]; then
  cp -f "$BIN_DST" "$BIN_DST.bak"
fi
install -m 0755 "$BIN_SRC" "$BIN_DST.tmp"
mv -f "$BIN_DST.tmp" "$BIN_DST"

ln -sfn "$PROJECT_DIR/static" "$RUNTIME_DIR/static"
ln -sfn "$PROJECT_DIR/icon.ico" "$RUNTIME_DIR/icon.ico"

cat > "$SERVICE_FILE" <<EOF
[Unit]
Description=HomeOS Family Decision, Finance, Investment & Resource System
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
WorkingDirectory=$RUNTIME_DIR
ExecStart=$BIN_DST
Environment=HOMEOS_BIND=0.0.0.0:18610
Environment=HOMEOS_DATA_DIR=$RUNTIME_DIR/data
Environment=HOMEOS_STATIC_DIR=$RUNTIME_DIR/static
Environment=HOMEOS_UPDATES_DIR=$RUNTIME_DIR/updates
Environment=RUST_LOG=homeos=info,tower_http=warn
Restart=on-failure
RestartSec=3

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
systemctl enable "$SERVICE_NAME"
systemctl restart "$SERVICE_NAME"

for _ in $(seq 1 20); do
  if curl -fsS --noproxy '*' http://127.0.0.1:18610/healthz >/dev/null 2>&1; then
    break
  fi
  sleep 0.5
done

HEALTH="$(curl -fsS --noproxy '*' http://127.0.0.1:18610/healthz)"
VER_JSON="$(curl -fsS --noproxy '*' http://127.0.0.1:18610/api/version)"
echo "Healthz: $HEALTH"
echo "Version: $VER_JSON"

echo "$VER_JSON" | grep -q "\"version\":\"$VERSION\"" || {
  echo "ERROR: running version does not match $VERSION" >&2
  exit 1
}
echo "Deployed HomeOS v$VERSION successfully."
