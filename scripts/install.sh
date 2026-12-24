#!/usr/bin/env bash
# Installs the assistant for the current user. Safe to run again to update.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/paths.sh

nice cargo build --release --quiet
install -D target/release/dickdive "$binary"

rm -rf "$shell_extension"
mkdir -p "$(dirname "$shell_extension")"
cp -r shell-extension "$shell_extension"
glib-compile-schemas "$shell_extension/schemas"

# The running shell only learns about new extensions at login, so the
# extension is added to the list directly instead of with gnome-extensions.
enabled=$(gsettings get org.gnome.shell enabled-extensions)
if [[ $enabled != *"'$uuid'"* ]]; then
    [[ $enabled == *"'"* ]] && enabled="${enabled%]}, '$uuid']" || enabled="['$uuid']"
    gsettings set org.gnome.shell enabled-extensions "$enabled"
fi

scripts/browser-host-manifest.sh "$binary" "$brave"

mkdir -p "$(dirname "$service")"
cat > "$service" <<UNIT
[Unit]
Description=dickdive desktop assistant
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=$binary run
Restart=on-failure

[Install]
WantedBy=graphical-session.target
UNIT
systemctl --user daemon-reload
systemctl --user enable --quiet dickdive.service
systemctl --user restart dickdive.service

cat <<NEXT
Kuruldu. Son iki adım:
  1. Brave'de brave://extensions sayfasını aç, "Geliştirici modu"nu aç,
     "Paketlenmemiş öğe yükle" ile şu klasörü seç: $PWD/browser-extension
  2. Oturumu kapatıp yeniden aç.
Sonra Ctrl+Alt+Boşluk ile balonu açabilirsin.
NEXT
