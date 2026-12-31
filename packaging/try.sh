#!/bin/sh
# Installs the package from dist/ on a fresh system and checks that it works,
# without a controller. Runs as root in a container that may use CAP_NET_RAW,
# because it changes the system.
set -eu
cd "$(dirname "$0")/.."

if command -v pacman > /dev/null; then
    pacman -Sy --noconfirm --needed archlinux-keyring > /dev/null
    pacman -U --noconfirm dist/*.pkg.tar.zst
    remove='pacman -R --noconfirm padguin'
elif command -v dnf > /dev/null; then
    dnf install -y ./dist/*.rpm
    remove='dnf remove -y padguin'
else
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -y --no-install-recommends ./dist/*.deb
    remove='apt-get remove -y padguin'
fi

echo "== Programs"
padguin version
padguin help > /dev/null
if ldd /usr/bin/padguin /usr/bin/padguin-window /usr/lib/padguin/padguin-link /usr/lib/padguin/padguin-usb | grep 'not found'; then
    exit 1
fi

echo "== Permissions"
getcap /usr/lib/padguin/padguin-link | grep cap_net_raw
getent group padguin
test "$(stat -c '%a %U %G' /usr/lib/padguin/padguin-usb)" = '2755 root padguin'
test -f /usr/lib/udev/rules.d/70-padguin.rules
# Without the device that shows who is at the computer, it must refuse.
if [ ! -e /dev/uhid ]; then
    for helper in 'padguin-link 0 00:00:00:00:00:00 public' 'padguin-usb check'; do
        if says=$(/usr/lib/padguin/$helper 2>&1); then
            exit 1
        fi
        echo "$says" | grep 'only whoever is using this computer'
    done
fi

echo "== Removing it"
$remove
test ! -e /usr/bin/padguin
for folder in /usr/lib/padguin /usr/share/doc/padguin /usr/share/licenses/padguin; do
    test ! -e $folder || { echo "it left $folder" >&2; exit 1; }
done
echo "It works."
