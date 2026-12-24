# Install locations, shared by install.sh and uninstall.sh.
uuid=dickdive@tibetmdk.github.io
data=${XDG_DATA_HOME:-$HOME/.local/share}
config=${XDG_CONFIG_HOME:-$HOME/.config}

binary=$HOME/.local/bin/dickdive
shell_extension=$data/gnome-shell/extensions/$uuid
brave=$config/BraveSoftware/Brave-Browser
service=$config/systemd/user/dickdive.service
