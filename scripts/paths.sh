# Install locations, shared by install.sh and uninstall.sh.
uuid=dickdive@tibetmdk.github.io
app_id=io.github.tibetmdk.Dickdive
data=${XDG_DATA_HOME:-$HOME/.local/share}
config=${XDG_CONFIG_HOME:-$HOME/.config}

binary=$HOME/.local/bin/dickdive
keys=$config/dickdive
models=$data/dickdive/models
setup=$data/dickdive/setup
brave_extension=$data/dickdive/brave
habits=${XDG_STATE_HOME:-$HOME/.local/state}/dickdive
shell_extension=$data/gnome-shell/extensions/$uuid
brave=$config/BraveSoftware/Brave-Browser
launcher=$data/applications/$app_id.desktop
setup_launcher=$data/applications/$app_id.Setup.desktop
icon=$data/icons/hicolor/scalable/apps/$app_id.svg
