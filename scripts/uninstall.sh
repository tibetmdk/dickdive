#!/usr/bin/env bash
# Removes everything install.sh added. The Brave extension is removed in Brave.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/paths.sh

systemctl --user disable --now dickdive.service || true
gnome-extensions disable "$uuid" || true
rm -rf "$shell_extension"
rm -f "$service" "$binary" "$brave"/NativeMessagingHosts/io.github.tibetmdk.dickdive.{json,sh}
systemctl --user daemon-reload
echo "Kaldırıldı."
