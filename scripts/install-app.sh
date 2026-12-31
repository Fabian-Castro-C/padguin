#!/bin/sh
# Adds the window of sw2pad to the menu of applications, for this user only.
# Usage: scripts/install-app.sh [--remove]
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
entry=$data/applications/sw2pad.desktop
icon=$data/icons/hicolor/scalable/apps/sw2pad.svg

if [ "${1:-}" = --remove ]; then
    rm -f "$entry" "$icon"
    echo "Removed."
    exit
fi

program=$root/target/release/sw2pad-window
if [ ! -x "$program" ]; then
    echo "Build it first: cargo build --release --workspace" >&2
    exit 1
fi
install -Dm644 "$root/window/ui/icon.svg" "$icon"
mkdir -p "$(dirname "$entry")"
cat > "$entry" <<END
[Desktop Entry]
Type=Application
Name=sw2pad
Comment=Use Switch 2 controllers as gamepads
Exec="$program"
Icon=sw2pad
Categories=Settings;HardwareSettings;
Keywords=controller;gamepad;joycon;switch;
StartupWMClass=sw2pad
END
echo "sw2pad is now in the menu of applications."
