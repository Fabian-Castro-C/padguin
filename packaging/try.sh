#!/bin/sh
# Installs the package from dist/ on a fresh system and checks that it works,
# without a controller. Runs as root in a container that may use CAP_NET_RAW,
# because it changes the system.
set -eu
cd "$(dirname "$0")/.."

if command -v pacman > /dev/null; then
    pacman -Sy --noconfirm --needed archlinux-keyring > /dev/null
    pacman -U --noconfirm dist/*.pkg.tar.zst
    remove='pacman -R --noconfirm sw2pad'
elif command -v dnf > /dev/null; then
    dnf install -y ./dist/*.rpm
    remove='dnf remove -y sw2pad'
else
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -y --no-install-recommends ./dist/*.deb
    remove='apt-get remove -y sw2pad'
fi

echo "== Programs"
sw2pad version
sw2pad help > /dev/null
if ldd /usr/bin/sw2pad /usr/bin/sw2pad-window /usr/lib/sw2pad/sw2pad-link | grep 'not found'; then
    exit 1
fi

echo "== Permissions"
getcap /usr/lib/sw2pad/sw2pad-link | grep cap_net_raw
getent group sw2pad
test -f /usr/lib/udev/rules.d/70-sw2pad.rules
# Without the device that shows who is at the computer, it must refuse.
if [ ! -e /dev/uhid ]; then
    if sw2pad_says=$(/usr/lib/sw2pad/sw2pad-link 0 00:00:00:00:00:00 public 2>&1); then
        exit 1
    fi
    echo "$sw2pad_says" | grep 'only whoever is using this computer'
fi

echo "== Removing it"
$remove
test ! -e /usr/bin/sw2pad
test ! -e /usr/lib/sw2pad/sw2pad-link
echo "It works."
