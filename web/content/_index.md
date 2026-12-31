+++
title = "sw2pad: Switch 2 controllers on Linux"

[extra]
headline = "Your Switch 2 controllers, on Linux"
intro = "sw2pad connects them over Bluetooth and turns them into gamepads that Steam and your games already know, with vibration and motion."
install = "Install"
read = "Read the documentation"

[extra.window]
title = "Change everything in one window"
text = "Choose what each button does, which gamepad games see and how strong it vibrates, for every game or for just one. If you prefer the terminal, sw2pad has a screen and commands for it too."
alt = "The window of sw2pad: a Pro Controller 2 with the button A chosen, and everything it can do instead"

[extra.holds]
title = "Three ways to use Joy-Con 2"

[[extra.holds.ways]]
pictures = ["left", "right"]
title = "Together"
text = "Both halves are one gamepad. They join on their own when you connect them."

[[extra.holds.ways]]
pictures = ["sideways-left", "sideways-right"]
title = "One for each player"
text = "Split them and each one is a gamepad, held sideways."

[[extra.holds.ways]]
pictures = ["resting-right"]
title = "As a mouse"
text = "Stand one on a table and slide it, like on the console."
+++

## What works with each controller

| | Pro Controller 2 | Pair of Joy-Con 2 | One Joy-Con 2 |
|---|---|---|---|
| Buttons and sticks | Yes | Yes | Yes, sideways |
| Vibration | Yes | Yes, in both | Yes |
| Motion | Yes | Yes, from the right one | Yes |
| Move the pointer by turning it | Yes | Yes, with the right one | Yes |
| Move the pointer on a table | No, it lacks the sensor | Yes, with either one | Yes |
| Connect by pressing any button | Yes | Yes | Yes |

You can use several controllers at the same time, each with its own kind of gamepad.

## Try it

Distributions do not have a package yet, so for now you build it. You need [Rust and a few other things](@/docs/install.md).

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
sudo scripts/install.sh
./target/release/sw2pad window
```
