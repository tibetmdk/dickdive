#!/usr/bin/env bash
# Runs a command inside a throwaway headless GNOME Shell with the extension on.
# DOCK=1 adds the dock of Ubuntu.
# Nothing here can reach the real desktop: settings, sockets and both D-Bus
# buses are private. Start it through dbus-run-session (see scripts/check.sh).
set -euo pipefail

root=$(realpath "$(dirname "$0")/../..")
uuid=dickdive@tibetmdk.github.io
work=$(mktemp -d /tmp/dickdive-shell-XXXXXX)

export XDG_RUNTIME_DIR=$work/run XDG_CONFIG_HOME=$work/config
export XDG_DATA_HOME=$work/data XDG_CACHE_HOME=$work/cache XDG_STATE_HOME=$work/state
export DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS
unset PULSE_SERVER PIPEWIRE_REMOTE
export GSETTINGS_BACKEND=keyfile WAYLAND_DISPLAY=$work/run/dickdive-test
unset DISPLAY XDG_SESSION_ID

mkdir -p -m 700 "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/gnome-shell/extensions"
cp -r "$root/shell-extension" "$XDG_DATA_HOME/gnome-shell/extensions/$uuid"
mkdir -p "$XDG_DATA_HOME/applications"
sed "s|@binary@|$root/target/debug/dickdive|" "$root/desktop/io.github.tibetmdk.Dickdive.desktop" \
    >"$XDG_DATA_HOME/applications/io.github.tibetmdk.Dickdive.desktop"
glib-compile-schemas "$XDG_DATA_HOME/gnome-shell/extensions/$uuid/schemas"
gsettings set org.gnome.shell enabled-extensions "['$uuid'${DOCK:+, 'ubuntu-dock@ubuntu.com'}]"
gsettings set org.gnome.shell welcome-dialog-last-shown-version '999'

# The screen is watched through PipeWire. This one does not see any hardware.
mkdir -p "$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d"
cat >"$XDG_CONFIG_HOME/wireplumber/wireplumber.conf.d/no-hardware.conf" <<'CONF'
wireplumber.profiles = {
  main = {
    hardware.audio = disabled
    hardware.bluetooth = disabled
    hardware.video-capture = disabled
  }
}
CONF
helpers=()
pipewire >"$work/pipewire.log" 2>&1 & helpers+=($!)
until [ -S "$XDG_RUNTIME_DIR/pipewire-0" ]; do sleep 0.05; done
wireplumber >"$work/wireplumber.log" 2>&1 & helpers+=($!)

if [ -n "${SOUND:-}" ]; then
    # A loudspeaker nobody hears, so that there is a volume to change.
    pipewire-pulse >"$work/pulse.log" 2>&1 & helpers+=($!)
    pw-cli create-node adapter '{ factory.name=support.null-audio-sink node.name=silence
        media.class=Audio/Sink object.linger=true audio.position=[FL FR] }' >/dev/null
fi

# Through this, applications tell where their buttons are.
/usr/libexec/at-spi-bus-launcher --launch-immediately >"$work/at-spi.log" 2>&1 & helpers+=($!)

gnome-shell --headless --unsafe-mode --no-x11 --virtual-monitor 1280x720 ${SECOND_MONITOR:+--virtual-monitor $SECOND_MONITOR} \
    --wayland-display dickdive-test >"$work/shell.log" 2>&1 &
shell=$!
trap 'kill "$shell" "${helpers[@]}" 2>/dev/null; wait "$shell" 2>/dev/null; rm -rf "$work"' EXIT

ready() {
    gdbus introspect --session --dest org.gnome.Shell \
        --object-path /io/github/tibetmdk/Dickdive/Overlay 2>/dev/null | grep -q ShowBubble
}
for _ in $(seq 100); do
    ready && break
    kill -0 "$shell" 2>/dev/null || break
    sleep 0.1
done
if ! ready; then
    echo "The extension did not start:"
    grep -A12 "Extension dickdive\|JS ERROR" "$work/shell.log" || tail -40 "$work/shell.log"
    exit 1
fi

status=0
"$@" || status=$?
grep -A12 "Extension dickdive\|JS ERROR" "$work/shell.log" || true
exit "$status"
