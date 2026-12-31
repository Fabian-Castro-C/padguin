#!/bin/sh
# Runs as root after removing the package.
if [ -d /run/systemd/system ]; then
    udevadm control --reload || true
fi
exit 0
