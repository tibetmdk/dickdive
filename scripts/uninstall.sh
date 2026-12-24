#!/usr/bin/env bash
# Removes everything install.sh added. The Brave extension is removed in Brave.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/paths.sh

"$binary" ask çık 2>/dev/null || true
gnome-extensions disable "$uuid" || true
rm -rf "$shell_extension" "$models" "$habits"
rm -f "$launcher" "$icon" "$binary" "$binary-voice" "$brave"/NativeMessagingHosts/io.github.tibetmdk.dickdive.{json,sh}
echo "Kaldırıldı."
