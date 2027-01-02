+++
title = "Configuration file"
description = "Every setting of config.toml, and what each one accepts."
weight = 11
[extra]
group = "reference"
+++

It is `~/.config/padguin/config.toml`. This command creates it, with examples, and opens it in your editor:

```sh
padguin config
```

The editor is the one in your `$VISUAL` or `$EDITOR` variable. If you have neither, the command only says where the file is, and you can open it with any text editor.

Changes apply about a second after you save it.

You can also change everything here from the [window](@/docs/window.md), from [the screen in the terminal](@/docs/terminal.md#every-setting) or with [`padguin set`](@/docs/commands.md#change-any-setting), which uses the same names. They write in this file and keep your comments. When you undo a setting they only remove its line.

## If there is a mistake

Padguin says in which line it is, in the window, in the terminal and with `padguin status`. Meanwhile it keeps the last good settings, or the usual ones if it has just started, and only your editor can change the file. A setting that does not exist counts as a mistake too, so check how you wrote it.

## A complete example

```toml
vibration = 80
xbox_letters = false

[buttons]
GL = "L3"
GR = "R3"

[mouse]
table = true
table_speed = 1.0
gyro = "off"
gyro_speed = 1.0

[mouse.buttons]
LeftSL = "BackClick"

[cemuhook]
enabled = true
port = 26760

[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
mouse.gyro = "ZL"
```

## Settings

| Setting | Accepts | If you leave it out |
|---|---|---|
| `vibration` | From 0 to 100 | `100` |
| `xbox_letters` | `true` or `false` | `false` |
| `buttons` | [Names of buttons](@/docs/buttons.md#in-the-file) | Every button does its own job |
| `mouse.table` | `true` or `false` | `true` |
| `mouse.table_speed` | From 0.1 to 10 | `1.0` |
| `mouse.gyro` | `"off"`, `"always"` or one button | `"off"` |
| `mouse.gyro_speed` | From 0.1 to 10 | `1.0` |
| `mouse.buttons` | Names of buttons | [Clicks](@/docs/mouse.md#slide-a-joy-con) |
| `cemuhook.enabled` | `true` or `false` | `true` |
| `cemuhook.port` | From 1024 to 65535 | `26760` |

- **`vibration`** is how strong controllers vibrate, in percent and without decimals.
- **`xbox_letters`** makes A, B, X and Y [go by their letter](@/docs/gamepads.md#if-you-want-a-to-be-a-on-an-xbox-gamepad), and not by their place, on an Xbox gamepad.
- **`buttons`** changes what buttons do: act like others, click or do nothing.
- **`mouse.table`** makes a Joy-Con on a table [a mouse](@/docs/mouse.md), and `mouse.buttons` is what its buttons do there.
- **`mouse.gyro`** is when turning a controller moves the pointer: never, always or while you hold a button.
- **`mouse.table_speed`** and **`mouse.gyro_speed`** are how fast the pointer moves in each case.
- **`cemuhook`** lets [emulators](@/docs/emulators.md) read motion, at that port.

## Inside a game

The [name of the game](@/docs/buttons.md#only-for-one-game) goes between quotes. A game accepts `mode`, `vibration`, `xbox_letters`, `buttons` and `mouse`. What you write in it is added to the settings for every game, and wins over them. The [modes](@/docs/gamepads.md) are `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` and `switch2`.

`mode` only exists inside a game. The gamepad of each player and that of everyone are not in this file: [choose them](@/docs/gamepads.md#change-it) in the window, in the terminal or with a command.
