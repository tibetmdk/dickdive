#!/usr/bin/env bash
# Removes everything install.sh added. The Brave extension is removed in Brave.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
source scripts/paths.sh

"$binary" ask çık 2>/dev/null || true
gnome-extensions disable "$uuid" || true
rm -rf "$shell_extension" "$brave_extension" "$setup" "$models" "$habits"
rm -f "$launcher" "$setup_launcher" "$icon" "$binary" "$binary-voice"
rm -f "$brave"/NativeMessagingHosts/io.github.tibetmdk.dickdive.{json,sh}
echo "Kaldırıldı."
[ ! -d "$keys" ] || echo "Anahtarların duruyor. Silmek için: rm -r $keys"
