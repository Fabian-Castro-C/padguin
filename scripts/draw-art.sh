#!/bin/sh
# Turns the drawings in window/art into the pictures that the window shows, for screens
# of up to twice the usual density. Run it after changing a drawing. The soft shadows
# take seconds to compute, so the window cannot do it on its own.
set -eu

cd "$(dirname "$0")/../window/art"
draw() {
    rsvg-convert --width "$2" "$1.svg" --output "pictures/$1.png"
}
mkdir -p pictures
draw pro 1800
draw left 510
draw right 510
draw stick 300
draw dpad 300
for gamepad in ps5 ps4 xbox xboxone; do
    draw "$gamepad" 960
done
for side in left right; do
    draw "resting-$side" 1120
    draw "sideways-$side" 1120
done
