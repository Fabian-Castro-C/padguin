+++
title = "What games see"
description = "Games do not know Switch 2 controllers yet, so sw2pad shows them a gamepad that they do know."
weight = 3
[extra]
group = "use"
+++

{{ <window page="gamepad" alt="The Gamepad page of the window, with PlayStation, Xbox and Switch gamepads to choose from" /> }}

## Which one to choose

| Name | Mode | Motion | Choose it |
|---|---|---|---|
| PS5 | `ps5` | Yes | For almost everything. This is what sw2pad uses unless you change it |
| PS5 with haptics | `ps5haptics` | Yes | For games with the detailed vibration of the PS5 |
| PS4 | `ps4` | Yes | If a game does not know the PS5 one |
| Xbox 360 | `xbox` | No | If a game does not know any PlayStation gamepad |
| Xbox One | `xboxone` | No | If a game prefers a newer Xbox gamepad |
| Switch | `switch` | Yes | To keep the letters of your controller |
| Switch 2 | `switch2` | Yes | To also have GL, GR and C. Few games know it yet |

With the PlayStation gamepads, many games show the symbols of PlayStation on the screen.

## Change it

Choose it in the **Gamepad** page of the window, press `m` in the terminal, or write its mode:

```sh
sw2pad mode xbox      # Everyone, also from now on
sw2pad mode xbox 2    # Only player 2
```

A game can have [its own gamepad](@/docs/buttons.md#only-for-one-game) too.

## Where each button goes

With PlayStation and Xbox gamepads, buttons go **by their place**: the lowest one is B on your controller, Cross on a PlayStation and A on an Xbox. This way they match what games show. With the Switch ones they go **by their letter**.

| Yours | PlayStation | Xbox |
|---|---|---|
| B, A, Y, X | Cross, Circle, Square, Triangle | A, B, X, Y |
| L, R | L1, R1 | LB, RB |
| ZL, ZR | L2, R2 | LT, RT |
| − and + | Create and Options | View and Menu |
| Home | PS | Xbox |
| Capture | Press the touchpad | Nothing |
| C | Mute, only on the PS5 ones | Nothing |
| GL, GR | Nothing | Nothing |

You can give a job to those that do nothing: [change what buttons do](@/docs/buttons.md).

## Vibration

Move the slider of the **Gamepad** page, use `←` and `→` in the terminal, or write a percentage:

```sh
sw2pad vibration 60
```

All the way up is as strong as sw2pad allows, which is a safe limit for the controller.
