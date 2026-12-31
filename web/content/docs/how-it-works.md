+++
title = "How it works"
description = "How a controller becomes a gamepad, and what each permission is for."
weight = 13
[extra]
group = "reference"
+++

Padguin is a translator between your controller and the games:

1. **It connects** to the controller over Bluetooth and asks it for its buttons, sticks and motion.
2. **It creates a virtual gamepad**, which Linux and games see as a real one.
3. **It passes everything on**: what you press goes to the game, and the vibration of the game goes to your controller.

It never connects to the internet.

## Virtual gamepads

Linux has official ways to create devices that do not exist. Padguin uses three, from the simplest to the most complete:

| Gamepad | What it imitates | How |
|---|---|---|
| Xbox 360, Xbox One, the mouse | Only the result: "A was pressed" | `uinput` |
| PS5, PS4, Switch | The gamepad inside: its messages, calibration and answers | `uhid` |
| PS5 with haptics, Switch 2 | The whole USB device, as if you had plugged in a cable | USB/IP, `vhci-hcd` |

The PS5 gamepad is also a sound card, and some games send their vibration as sound. That is why the one with haptics needs a whole USB device.

Whoever plugs in a virtual USB device decides what it is, and it could be a keyboard or a disk. So Padguin does not do it: a separate helper does, and it only knows how to be one of these two gamepads.

## A fast connection

Linux usually lets a Bluetooth Low Energy device speak every 30 to 50 milliseconds. Padguin asks for 7.5, which are 133 readings per second, and for the 2 Mbit/s radio mode if your system has it. It only does this for the controllers, and the rest of your Bluetooth stays as it was.

## Permissions

Padguin runs as your user, never as root. The package, or `scripts/install.sh` if you compile it, gives it exactly this:

| What | Why | For whom |
|---|---|---|
| `padguin-link`, a small helper with the `CAP_NET_RAW` permission | Opens the fast link, with the address that the controller remembers | Whoever is using the computer |
| Access to `/dev/uinput` | Creates Xbox gamepads and the mouse | Whoever is using the computer |
| Access to `/dev/uhid` | Creates PS5, PS4 and Switch gamepads | Whoever is using the computer |
| `padguin-usb`, a small helper that belongs to the group `padguin`. Only that group may plug in virtual USB devices, and nobody has to join it | Plugs in PS5 with haptics and Switch 2 gamepads, and nothing else | Whoever is using the computer |
| The `uinput`, `uhid` and `vhci-hcd` modules of Linux | Loads them when the computer starts, because the gamepads need them | Everyone |
| A rule for WirePlumber | Keeps the sound card of the PS5 gamepad from becoming your main one | Everyone |

Access to `/dev/uinput` and `/dev/uhid` is powerful: any program that you run could use it to act as a keyboard or another device. All of this goes away when you [remove Padguin](@/docs/install.md#remove-it).

## Its files

| Where | What |
|---|---|
| `~/.config/padguin/config.toml` | [Your settings](@/docs/config.md) |
| `~/.local/state/padguin` | What Padguin remembers: the gamepad for everyone, whether Joy-Con join, and the theme of the window |
| `~/.config/systemd/user/padguin.service` | The background service. Padguin writes it, and replaces any change |
| `~/.local/share/applications/padguin.desktop` | The window in the menu, if you compiled Padguin and ran `scripts/install-app.sh` |

If you set `XDG_CONFIG_HOME`, `XDG_STATE_HOME` or `XDG_DATA_HOME`, Padguin uses those folders.
