+++
title = "How it works"
description = "How a controller becomes a gamepad, and what each permission is for."
weight = 13
[extra]
group = "reference"
+++

sw2pad is a translator between your controller and the games:

1. **It connects** to the controller over Bluetooth and asks it for its buttons, sticks and motion.
2. **It creates a virtual gamepad**, which Linux and games see as a real one.
3. **It passes everything on**: what you press goes to the game, and the vibration of the game goes to your controller.

It never connects to the internet.

## Virtual gamepads

Linux has official ways to create devices that do not exist. sw2pad uses three, from the simplest to the most complete:

| Gamepad | What it imitates | How |
|---|---|---|
| Xbox 360, Xbox One, the mouse | Only the result: "A was pressed" | `uinput` |
| PS5, PS4, Switch | The gamepad inside: its messages, calibration and answers | `uhid` |
| PS5 with haptics, Switch 2 | The whole USB device, as if you had plugged in a cable | USB/IP, `vhci-hcd` |

The PS5 gamepad is also a sound card, and some games send their vibration as sound. That is why the one with haptics needs a whole USB device.

## A fast connection

Linux usually lets a Bluetooth Low Energy device speak every 30 to 50 milliseconds. sw2pad asks for 7.5, which are 133 readings per second, and for the 2 Mbit/s radio mode if your system has it. It only does this for the controllers, and the rest of your Bluetooth stays as it was.

## Permissions

sw2pad runs as your user, never as root. The package, or `scripts/install.sh` if you compile it, gives it exactly this:

| What | Why | For whom |
|---|---|---|
| `sw2pad-link`, a small helper with the `CAP_NET_RAW` permission | Opens the fast link, with the address that the controller remembers | Whoever is using the computer |
| Access to `/dev/uinput` | Creates Xbox gamepads and the mouse | Whoever is using the computer |
| Access to `/dev/uhid` | Creates PS5, PS4 and Switch gamepads | Whoever is using the computer |
| Permission to plug in virtual USB devices | Creates PS5 with haptics and Switch 2 gamepads | The group `sw2pad`, [empty until you add someone](@/docs/install.md#two-gamepads-need-one-more-step) |
| The `uinput`, `uhid` and `vhci-hcd` modules of Linux | Loads them when the computer starts, because the gamepads need them | Everyone |
| A rule for WirePlumber | Keeps the sound card of the PS5 gamepad from becoming your main one | Everyone |

These permissions are powerful: any program that you run could use them to act as a keyboard or another device. They go away when you [remove sw2pad](@/docs/install.md#remove-it).

## Its files

| Where | What |
|---|---|
| `~/.config/sw2pad/config.toml` | [Your settings](@/docs/config.md) |
| `~/.local/state/sw2pad` | What sw2pad remembers: the gamepad for everyone, whether Joy-Con join, and the theme of the window |
| `~/.config/systemd/user/sw2pad.service` | The background service. sw2pad writes it, and replaces any change |
| `~/.local/share/applications/sw2pad.desktop` | The window in the menu, if you compiled sw2pad and ran `scripts/install-app.sh` |

If you set `XDG_CONFIG_HOME`, `XDG_STATE_HOME` or `XDG_DATA_HOME`, sw2pad uses those folders.
