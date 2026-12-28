#!/usr/bin/env bash
# Installs the assistant for the current user, without root. Safe to run again to
# update. Nothing starts by itself: the assistant runs only when it is opened.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
source scripts/paths.sh

fail() {
    printf '\n%s\n' "$@" >&2
    exit 1
}

[ "$(id -u)" != 0 ] || fail "sudo ile çalıştırma; kendi kullanıcınla kurulur."

version=$(gnome-shell --version 2>/dev/null | grep -oE '[0-9]+' | head -1 || true)
[ "$version" = 50 ] || fail \
    "dickdive şimdilik yalnızca GNOME 50 ile (Ubuntu 26.04) çalışır." \
    "Bu bilgisayarda bulunan: GNOME ${version:-yok}"

# Ubuntu brings most of these along.
packages=()
command -v gjs >/dev/null || packages+=(gjs)
command -v curl >/dev/null || packages+=(curl)
command -v pw-record >/dev/null || packages+=(pipewire-bin)
command -v wpctl >/dev/null || packages+=(wireplumber)
command -v gst-launch-1.0 >/dev/null || packages+=(gstreamer1.0-tools)
if command -v gst-inspect-1.0 >/dev/null; then
    gst-inspect-1.0 --exists pipewiresrc || packages+=(gstreamer1.0-pipewire)
    gst-inspect-1.0 --exists gdkpixbufoverlay || packages+=(gstreamer1.0-plugins-good)
else
    packages+=(gstreamer1.0-pipewire gstreamer1.0-plugins-good)
fi

# A downloaded package has the programs in it. Otherwise they are built here.
built=bin
if [ ! -x bin/dickdive ]; then
    built=target/release
    command -v cmake >/dev/null || packages+=(cmake)
    # Only its library is needed, which often is there without the program.
    command -v clang >/dev/null || [[ $(ldconfig -p) == *libclang[.-][s0-9]* ]] || packages+=(clang)
    command -v g++ >/dev/null || packages+=(g++)
fi
[ ${#packages[@]} = 0 ] || fail \
    "Önce şunları kur, sonra bu betiği yeniden çalıştır:" \
    "  sudo apt install ${packages[*]}"

if [ "$built" != bin ]; then
    command -v cargo >/dev/null || fail \
        "Kaynaktan kurmak için Rust gerekir: https://rustup.rs" \
        "Derlemeden kurmak istersen hazır paketi indir: https://github.com/tibetmdk/dickdive/releases"
    # The part that uses the graphics card needs Nvidia's compiler.
    features=()
    command -v nvcc >/dev/null || features=(--no-default-features)
    echo "Derleniyor, birkaç dakika sürer…"
    nice cargo build --release --quiet -p dickdive
    nice cargo build --release --quiet -p dickdive-voice "${features[@]}"
fi
install -D "$built/dickdive" "$binary"
install -D "$built/dickdive-voice" "$binary-voice"

# Copied, so that this folder can be deleted afterwards.
rm -rf "$shell_extension" "$brave_extension" "$setup"
mkdir -p "$(dirname "$shell_extension")" "$(dirname "$setup")"
cp -r shell-extension "$shell_extension"
cp -r browser-extension "$brave_extension"
cp -r setup "$setup"
install -m755 scripts/voice-models.sh "$setup/voice-models.sh"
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
sed "s|@binary@|$binary|" "desktop/$app_id.desktop" >"$launcher"
sed "s|@binary@|$binary|" "desktop/$app_id.Setup.desktop" >"$setup_launcher"

# Whoever only updates has been through the setup already.
if [ -f "$keys/gemini.key" ]; then
    echo "Güncellendi. Yenisi, oturumu kapatıp açınca kullanılır."
else
    echo "Yüklendi. Kalanı için kurulum penceresi açılıyor."
    "$binary" setup
fi
