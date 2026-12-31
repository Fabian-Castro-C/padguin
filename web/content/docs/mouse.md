+++
title = "Use it as a mouse"
description = "Slide a Joy-Con on a table, or turn any controller in the air."
weight = 8
[extra]
group = "use"
+++

{{ <window page="motion" alt="The Motion and mouse page of the window, with the Joy-Con as a mouse and the gyroscope as a mouse" /> }}

Both ways are in the **Motion and mouse** page of [the window](@/docs/window.md). In [the terminal](@/docs/terminal.md#every-setting), press `c` and look for **Mouse**.

## Slide a Joy-Con

{{ <drawing name="resting-right" alt="A right Joy-Con 2 standing on its rail on a table" /> }}

Stand it on a table, on its rail, and slide it. It is on from the start. You can lift it to reach further, like any mouse, and it is a gamepad again when you turn it and its rail stops pointing down.

| Button | Does |
|---|---|
| L or R | Left click |
| ZL or ZR | Right click |
| Press the stick | Middle click |
| Move the stick | Scroll |

The rest of its buttons, and the other Joy-Con of the pair, keep working as a gamepad.

If the pointer jumps or does not move, try another surface. Sensors like this one have trouble with glass and with very shiny tables.

The Pro Controller 2 does not have this sensor.

### Change its buttons

{{ <window page="table" alt="The Buttons page of the window in On a table, with SL of the left Joy-Con as the back button of the mouse" /> }}

In the **Buttons** page of the window, choose **On a table** and click a button of the drawing. What you choose there only counts while its Joy-Con is on the table.

In the terminal they are at the end of the settings, in **Buttons of a Joy-Con on a table**. With a command:

```sh
padguin set mouse.buttons.LeftSL BackClick
```

The names are those on the Joy-Con, also if you hold it sideways the rest of the time.

## Turn a controller

With the gyroscope, the pointer follows where you aim. It is useful in games that only understand the mouse. It is off until you choose when to use it:

- **While holding a button**, so that you can move the controller freely the rest of the time.
- **Always**.

The button is `ZL` until you choose another one, with **Hold another button** in the window or with a command:

```sh
padguin set mouse.gyro ZR          # While you hold ZR
padguin set mouse.gyro always      # All the time
```

It works with every controller. In a pair of Joy-Con, it is the right one that aims.

The button that you hold still does its own job in the game. If you hold a single Joy-Con sideways, `ZL` is its L or R button.

The gyroscope only moves the pointer. To click too, [give a click to a button](@/docs/buttons.md), such as `GL = "LeftClick"`.

## In the file

```toml
[mouse]
table = true
table_speed = 1.5
gyro = "ZL"          # or "always", or "off"
gyro_speed = 1.0

[mouse.buttons]      # Only while the Joy-Con is on a table
LeftSL = "BackClick"
```

Speeds go from 0.1 to 10, and 2 is twice as fast as usual. To use it in one game only, put it [in that game](@/docs/buttons.md#only-for-one-game):

```toml
[games."Some Game"]
mouse.gyro = "ZL"
```
