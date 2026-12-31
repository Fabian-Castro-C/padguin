+++
title = "Use it as a mouse"
description = "Slide a Joy-Con on a table, or turn any controller in the air."
weight = 6
[extra]
group = "use"
+++

{{ <window page="motion" alt="The Motion and mouse page of the window, with the Joy-Con as a mouse and the gyroscope as a mouse" /> }}

Both ways are in the **Motion and mouse** page of the window.

## Slide a Joy-Con

{{ <drawing name="resting-right" alt="A right Joy-Con 2 standing on its rail on a table" /> }}

Stand it on a table, on its rail, and slide it. It is on from the start, and stops being a mouse when you lift it.

| Button | Does |
|---|---|
| L or R | Left click |
| ZL or ZR | Right click |
| Press the stick | Middle click |
| Move the stick | Scroll |

If the pointer jumps or does not move, try another surface. Sensors like this one have trouble with glass and with very shiny tables.

The Pro Controller 2 does not have this sensor.

## Turn a controller

With the gyroscope, the pointer follows where you aim. It is useful in games that only understand the mouse. It is off until you choose when to use it:

- **While holding a button**, so that you can move the controller freely the rest of the time.
- **Always**.

It works with every controller. In a pair of Joy-Con, it is the right one that aims.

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

Speeds go from 0.1 to 10, and 2 is twice as fast as usual. To use it in one game only, put it in that game:

```toml
[games."Some Game"]
mouse.gyro = "ZL"
```
