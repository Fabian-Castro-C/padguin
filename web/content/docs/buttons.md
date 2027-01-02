+++
title = "Change what buttons do"
description = "Make a button act like another one, click the mouse or do nothing, also for a single game."
weight = 7
[extra]
group = "use"
+++

## In the window

{{ <window page="buttons" alt="The Buttons page of the window, with a Pro Controller 2 and what its buttons can do" /> }}

1. In the **Buttons** page, click a button of the drawing, or press it on your controller.
2. Choose what it does: another button, a click of the mouse, or nothing.

Your changes are listed under the drawing. Press the ✕ of one to undo it, or **Undo all**. They apply right away, and to all of your controllers.

Another card shows [the gamepad that games see](@/docs/window.md#what-games-see) and where each button ends up. Press one to check your changes, without opening a game.

> [!NOTE]
> If A and B, or X and Y, are the other way around on an Xbox gamepad, you do not need to swap them here: [there is a switch for that](@/docs/gamepads.md#if-you-want-a-to-be-a-on-an-xbox-gamepad).

## In the terminal

In [the screen](@/docs/terminal.md#every-setting), press `c` and go down to **Buttons**. On a button, press <kbd>Enter</kbd> and write what it does. <kbd>Backspace</kbd> gives it its own job back.

With commands:

```sh
padguin set buttons.GL L3          # GL presses the left stick
padguin set buttons.GR ZL+R        # Several at once
padguin set buttons.C none         # Nothing
padguin set buttons.GL default     # Its own job again
```

The names are the same as [in the file](#in-the-file).

## In the file

```sh
padguin config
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

Both sides use the names of your controller, whatever gamepad games see. Capital letters do not matter. To swap two buttons, write both: `A = "B"` and `B = "A"`.

| | Names |
|---|---|
| Front | `A` `B` `X` `Y` `Up` `Down` `Left` `Right` |
| Top | `L` `R` `ZL` `ZR` |
| Back | `GL` `GR` |
| Sticks | `L3` `R3`, or `LStick` `RStick` |
| Middle | `Plus` `Minus` `Home` `Capture` `C`. The last two are also `Touchpad` and `Mute` |
| Rail of the Joy-Con | `LeftSL` `LeftSR` `RightSL` `RightSR` |
| Mouse, only on the right | `LeftClick` `RightClick` `MiddleClick` `BackClick` `ForwardClick` |

A Joy-Con held sideways uses the names of [what its buttons work as](@/docs/joy-con.md#one-for-each-player): its SL is `L`. The names of the rail are for a pair.

## Only for one game

In the window, start the game and choose it in **Settings for**, or write its name there. In the terminal, press `c` and do the same in **Settings for**. With a command, add the name of the game:

```sh
padguin set --game "Fall Guys" buttons.GL A
```

In the file:

```toml
[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
```

What you do not write stays as it is for the other games. To give a button its own job back in this game only, make it act as itself: `buttons.GL = "GL"`. When you close the game, everything goes back to normal.

To forget all the settings of a game, use the list of **Settings for** in [the window](@/docs/window.md#for-every-game-or-for-one), or write `padguin set --game "Fall Guys" default`.

While you play a game of Steam, Padguin shows its name, which is that of its folder. Its number in Steam works too. For the rest, use the name of the program, without `.exe`: Padguin only recognizes them once they have settings. It can be any program, not only a game.

Capital letters, spaces and punctuation do not matter: `fallguys` is the same.
