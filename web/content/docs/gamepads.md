+++
title = "What games see"
description = "Games do not know Switch 2 controllers yet, so Padguin shows them a gamepad that they do know."
weight = 5
[extra]
group = "use"
+++

{{ <window page="gamepad" alt="The Gamepad page of the window, with PlayStation, Xbox and Switch gamepads to choose from" /> }}

## Which one to choose

| Name | Mode | Motion | Choose it |
|---|---|---|---|
| PS5 | `ps5` | Yes | For almost everything. This is what Padguin uses unless you change it |
| PS5 with haptics | `ps5haptics` | Yes | For games with the detailed vibration of the PS5 |
| PS4 | `ps4` | Yes | If a game does not know the PS5 one |
| Xbox 360 | `xbox` | No | If a game does not know any PlayStation gamepad |
| Xbox One | `xboxone` | No | If a game prefers a newer Xbox gamepad |
| Switch | `switch` | Yes | To keep the letters of your controller |
| Switch 2 | `switch2` | Yes | To also have GL, GR and C. Few games know it yet |

With the PlayStation gamepads, many games show the symbols of PlayStation on the screen.

## Change it

| For | In the window | In the terminal | With a command |
|---|---|---|---|
| Everyone | **Settings**, **Every player** | `M`, or `c` and **Gamepad for everyone** | `padguin mode xbox` |
| One player | The **Gamepad** page | `m` | `padguin mode xbox 2` |
| One game | The same page, with the game in **Settings for** | `c`, and then the game in **Settings for** | `padguin set --game "Fall Guys" mode xbox` |

- **For everyone**, it is also for the controllers that you connect later, and Padguin remembers it. If there is only one player, the **Gamepad** page does this too.
- **For one player**, it lasts until they disconnect.
- **For one game**, every player gets that gamepad while you play it. [How to call a game](@/docs/buttons.md#only-for-one-game).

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

The directions and pressing the sticks work the same in all of them. The `switch` gamepad does not have GL, GR and C, and `switch2` has every button.

You can give a job to those that do nothing: [change what buttons do](@/docs/buttons.md).

To see it live, press a button with the **Buttons** page of [the window](@/docs/window.md#what-games-see) open: the gamepad that games see lights up next to your controller.

## If you want A to be A on an Xbox gamepad

An Xbox gamepad has the same letters as your controller, but in other places. Going by the place, your B is A for the game, and your Y is X. You can choose the letters instead, and then A is A, B is B, X is X and Y is Y.

| In the window | In the terminal | With a command |
|---|---|---|
| **A is A, and X is X**, in the **Gamepad** page, with an Xbox one chosen | `c`, and then **On an Xbox gamepad, A is A** | `padguin set xbox_letters on` |

- **When a game says *press A***, you press the button that says A. It is not where an Xbox gamepad has it, so games that count on the place, like those where you jump with the lowest one, feel different.
- **For one game**, choose it first in **Settings for**, or write `padguin set --game "Fall Guys" xbox_letters on`.
- **It is only for the Xbox 360 and Xbox One gamepads.** The Switch ones always go by the letter.

## Vibration

Move the slider of the **Gamepad** page, use `←` and `→` in the terminal, or write a percentage:

```sh
padguin vibration 60
```

All the way up is as strong as Padguin allows, which is a safe limit for the controller. If the game that you are playing has [a vibration of its own](@/docs/buttons.md#only-for-one-game), those keys and that command change that one.

## Good to know

- **ZL and ZR** are plain buttons on these controllers, so games see the triggers pressed all the way or not at all.
- **The touchpad** of a PlayStation gamepad can be pressed, but nothing slides on it.
- **The battery** that games and Steam show is always full. [Padguin shows the real one](@/docs/connect.md#know-who-is-who).
- **PS5 with haptics** does not have a loudspeaker or a microphone. If a game plays a sound there, you do not hear it.
