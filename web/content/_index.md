+++
title = "Padguin: Switch 2 controllers on Linux, over Bluetooth"

[extra]
headline = ["Your Switch\u00A02 controllers,", "on Linux"]
intro = "Padguin connects them over Bluetooth and shows each game the gamepad that it knows: PS5, Xbox or Switch. With vibration and motion."
install = "Install"
read = "Read the documentation"
facts = [["Never runs as root", "It uses only the permissions that you give it, once."], ["Never goes online", "Everything stays between your controller and your computer."], ["Free software", "GPL 3 or later, written in Rust."]]

[extra.stage]
hold = "You hold"
model = "Pro Controller 2"
see = "Games see"
line = "Move the line that turns one gamepad into the other"
hint = "Press a button, here or on a gamepad that you have connected."

[extra.pace]
title = "It listens 133 times a second"
text = "Linux usually lets a Bluetooth controller speak every 30 to 50 milliseconds. Padguin asks it for a reading every 7.5, so a quick flick of the stick arrives as you made it, and not in steps."
before = "Linux on its own"
after = "With Padguin"
note = "Measured with a Pro Controller 2."
hint = "Move your pointer up and down here."

[extra.modes]
title = "Seven gamepads in one"
text = "Choose one for each player, or for a single game."

[extra.window]
title = "Change anything in the window, or in the terminal"
text = "What each button does, how strong it vibrates, which gamepad each game sees. Every setting can be for all your games or for only one, and you see live what reaches them."
alt = "The window of Padguin: a Pro Controller 2 with the button B pressed, everything it can do instead, and the Xbox gamepad that games see"
terminal = "The screen of Padguin in the terminal, with two players"

[extra.holds]
title = "Joy-Con 2, however you hold them"

[[extra.holds.ways]]
id = "together"
pictures = ["left", "right"]
title = "Together"
text = "They join on their own when you connect both halves."

[[extra.holds.ways]]
id = "apart"
pictures = ["sideways-left", "sideways-right"]
title = "One for each player"
text = "Split them and hold each one sideways."

[[extra.holds.ways]]
id = "mouse"
pictures = ["resting-right"]
title = "As a mouse"
text = "Stand one on the table and slide it, like on the console."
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

Once installed, Padguin updates with the rest of your system. You can also [compile it](@/docs/install.md#compile-it).

```sh
# Debian, Ubuntu
sudo wget -P /etc/apt/sources.list.d https://fabian-castro-c.github.io/padguin/packages/padguin.sources
sudo apt update && sudo apt install padguin

# Fedora
sudo curl -o /etc/yum.repos.d/padguin.repo https://fabian-castro-c.github.io/padguin/packages/padguin.repo
sudo dnf install padguin

# Arch, Manjaro, Omarchy
curl -O https://fabian-castro-c.github.io/padguin/packages/key.asc
sudo pacman-key --add key.asc
sudo pacman-key --lsign-key 22242893A6F28F3E22E9E2EF625A45635A3B00D1
sudo curl -o /etc/pacman.d/padguin.conf https://fabian-castro-c.github.io/padguin/packages/padguin.conf
echo 'Include = /etc/pacman.d/padguin.conf' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu padguin
```
