+++
title = "Change what buttons do"
description = "Make a button act like another one, click the mouse or do nothing, also for a single game."
weight = 5
[extra]
group = "use"
+++

## In the window

{{ <window page="buttons" alt="The Buttons page of the window, with a Pro Controller 2 and what its buttons can do" /> }}

1. In the **Buttons** page, click a button of the drawing, or press it on your controller.
2. Choose what it does: another button, a click of the mouse, or nothing.

Your changes are listed under the drawing. Click on one to undo it. They apply right away, and to all of your controllers.

## In the file

```sh
sw2pad config
```

This opens the [configuration file](@/docs/config.md). Changes apply when you save it.

```toml
[buttons]
GL = "L3"
GR = "ZL+R"
C = "none"
```

- **On the left**, the button that you press.
- **On the right**, what it does. Join several with `+`, or use `"none"`.

Both sides use the names of your controller, whatever gamepad games see.

| | Names |
|---|---|
| Front | `A` `B` `X` `Y` `Up` `Down` `Left` `Right` |
| Top | `L` `R` `ZL` `ZR` |
| Back | `GL` `GR` |
| Sticks | `L3` `R3`, or `LStick` `RStick` |
| Middle | `Plus` `Minus` `Home` `Capture` `C` |
| Rail of the Joy-Con | `LeftSL` `LeftSR` `RightSL` `RightSR` |
| Mouse, only on the right | `LeftClick` `RightClick` `MiddleClick` `BackClick` `ForwardClick` |

## Only for one game

In the window, start the game and choose it in **Settings for**. In the file:

```toml
[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
```

What you do not write stays as it is for the other games. When you close the game, everything goes back to normal.

While you play, sw2pad shows the name of the game. For games of Steam it is the name of their folder, and their number works too. For the rest, use the name of the program. Capital letters, spaces and punctuation do not matter: `fallguys` is the same.
