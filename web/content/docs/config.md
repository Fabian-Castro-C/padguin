+++
title = "Configuration file"
description = "Every setting of config.toml, and what each one accepts."
weight = 9
[extra]
group = "reference"
+++

It is `~/.config/sw2pad/config.toml`. This command creates it, with examples, and opens it in your editor:

```sh
sw2pad config
```

Changes apply when you save it. If there is a mistake, sw2pad says in which line and keeps the last good settings. What you change in the window is written here too, and your comments stay.

## A complete example

```toml
vibration = 80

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
| `buttons` | [Names of buttons](@/docs/buttons.md#in-the-file) | Every button does its own job |
| `mouse.table` | `true` or `false` | `true` |
| `mouse.table_speed` | From 0.1 to 10 | `1.0` |
| `mouse.gyro` | `"off"`, `"always"` or a button | `"off"` |
| `mouse.gyro_speed` | From 0.1 to 10 | `1.0` |
| `mouse.buttons` | Names of buttons | [Clicks](@/docs/mouse.md#slide-a-joy-con) |
| `cemuhook.enabled` | `true` or `false` | `true` |
| `cemuhook.port` | From 1024 to 65535 | `26760` |

## Inside a game

A game accepts `mode`, `vibration`, `buttons` and `mouse`. The [modes](@/docs/gamepads.md) are `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` and `switch2`.

`mode` only exists inside a game. For the rest, [choose it](@/docs/gamepads.md#change-it) in the window or with a command.
