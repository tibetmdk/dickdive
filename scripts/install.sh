#!/usr/bin/env bash
# Installs the assistant for the current user. Safe to run again to update.
# Nothing starts by itself: the assistant runs only when the person opens it.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/paths.sh

# Watching the screen and recording need these, which Ubuntu brings along.
for program in gst-launch-1.0 pw-record wpctl; do
    command -v "$program" >/dev/null || { echo "Eksik program: $program"; exit 1; }
done
gst-inspect-1.0 --exists pipewiresrc || { echo "Eksik paket: gstreamer1.0-pipewire"; exit 1; }
gst-inspect-1.0 --exists gdkpixbufoverlay || { echo "Eksik paket: gstreamer1.0-plugins-good"; exit 1; }

# The part that uses the graphics card needs Nvidia's compiler.
features=()
command -v nvcc >/dev/null || features=(--no-default-features)
nice cargo build --release --quiet -p dickdive
nice cargo build --release --quiet -p dickdive-voice "${features[@]}"
scripts/voice-models.sh "$models"
install -D target/release/dickdive "$binary"
install -D target/release/dickdive-voice "$binary-voice"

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

install -Dm644 "desktop/$app_id.svg" "$icon"
mkdir -p "$(dirname "$launcher")"
sed "s|@binary@|$binary|" "desktop/$app_id.desktop" > "$launcher"

cat <<NEXT
Kuruldu. Son iki adım:
  1. Brave'de brave://extensions sayfasını aç, "Geliştirici modu"nu aç,
     "Paketlenmemiş öğe yükle" ile şu klasörü seç: $PWD/browser-extension
  2. Oturumu kapatıp yeniden aç.
Sonra uygulamalar menüsünden dickdive'ı aç. Ctrl+Alt+Boşluk ile yaz,
Ctrl+Alt+V ile konuş.
NEXT
