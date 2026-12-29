#!/bin/sh
# Installs the release build and its menu entry for the current user.
# `install.sh remove` takes them away.
set -eu
here=$(dirname "$(readlink -f "$0")")
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin/iphone-master
entry=$data/applications/iphone-master.desktop
icon=$data/icons/hicolor/scalable/apps/iphone-master.svg

if [ "${1:-}" = remove ]; then
    rm -f "$bin" "$entry" "$icon"
    exit
fi
install -Dm755 "$here/../../target/release/iphone-master" "$bin"
install -Dm644 "$here/iphone-master.svg" "$icon"
install -Dm644 "$here/iphone-master.desktop" "$entry"
# Launchers do not always have ~/.local/bin in their PATH
sed -i "s|^Exec=.*|Exec=\"$bin\"|" "$entry"
echo "Installed: $bin"
