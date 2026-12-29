#!/bin/sh
# Installs the iwd setup and undoes it if Wi-Fi does not come back by itself.
# `install.sh remove` takes it away.
set -eu
here=$(dirname "$(readlink -f "$0")")
unit=/etc/systemd/system/iwd.service.d/iphone-master.conf
nm=/etc/NetworkManager/conf.d/iphone-master.conf

apply() {
    rm -rf /run/systemd/system/iwd.service.d
    systemctl daemon-reload
    systemctl restart iwd NetworkManager
}
connected() {
    for _ in $(seq 30); do
        sleep 1
        nmcli -t -f TYPE,STATE dev | grep -q '^wifi:connected$' && return 0
    done
    return 1
}
remove() {
    rm -f "$unit" "$nm"
    apply
}

if [ "${1:-}" = remove ]; then
    remove
    exit
fi
install -Dm644 "$here/iwd.service.conf" "$unit"
install -Dm644 "$here/networkmanager.conf" "$nm"
apply
if connected; then
    echo "Listo: el Wi-Fi se reconecta solo"
else
    remove
    echo "El Wi-Fi no volvió: configuración retirada" >&2
    exit 1
fi
