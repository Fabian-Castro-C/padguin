+++
title = "The screen in the terminal"
description = "The same controls without leaving the terminal, key by key."
weight = 4
[extra]
group = "use"
+++

```sh
padguin
```

This starts Padguin if it was stopped, and opens the screen. Everything here can also be done with [commands](@/docs/commands.md), or in [the window](@/docs/window.md).

You can close it with <kbd>q</kbd>, <kbd>Esc</kbd> or <kbd>Ctrl</kbd> <kbd>C</kbd>. **Your controllers keep working**, because Padguin stays in the background.

## What you see

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Player 1  PS5 gamepad                                          │
│     Joy-Con 2 (L)     ━━━━━━━━━ 100%                             │
│     Joy-Con 2 (R)     ━━━━━━━━━ 66%                              │
│                                                                  │
│   Player 2  Xbox 360 gamepad                                     │
│     Pro Controller 2  ━━━━━━━━━ 55%  not paired                  │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   < > reorder   m gamepad   M for all   j join   s split
p pair   ←→ vibration   e emulators   a autostart   x stop   q close
```

| Part | What it says |
|---|---|
| `▸` | The player that you chose. Many keys are for them |
| `Player 1` | Their number, the same as in the lights of the controller |
| `PS5 gamepad` | [What games see](@/docs/gamepads.md) |
| The bar and the percentage | The battery. It turns red when it is almost empty, and adds `charging` while it charges |
| `not paired` | You connected it with Sync, and it does not remember this computer yet |
| `Playing Fall Guys` | The game that is running. It adds `with its own settings` if [you gave it some](@/docs/buttons.md#only-for-one-game) |
| `vibration 80%` | How strong controllers vibrate |
| `emulators on` | [Emulators](@/docs/emulators.md) can read motion. If it is red, another program is using the port |
| `autostart off` | Whether Padguin starts when you log in |

The battery can take a moment to appear. If something fails, such as Bluetooth or the [configuration file](@/docs/config.md), it is written in red above the players.

The two lines at the bottom are the keys. In a narrow terminal the last ones do not fit, but they work all the same.

## Choose a player

- <kbd>↑</kbd> and <kbd>↓</kbd> move the `▸`.
- <kbd>&lt;</kbd> and <kbd>&gt;</kbd> move the player up or down in the list, which gives them another number. The `▸` goes with them.

## For the chosen player

### `m`: change the gamepad

Goes to the next kind of gamepad: PS5, PS5 with haptics, PS4, Xbox 360, Xbox One, Switch, Switch 2, and PS5 again. It lasts until the player disconnects.

With a capital <kbd>M</kbd>, everyone gets that next one. It is also for the controllers that you connect later, and Padguin remembers it.

### `s`: split a pair

Each Joy-Con becomes a player. The left one keeps the number.

### `j`: join two Joy-Con

If there is only one that fits, they join right away. If there are several, Padguin waits for you to choose:

```text
▸ Player 1  PS5 gamepad  joining...
    Joy-Con 2 (L)     ━━━━━━━━━ 100%

  Player 2  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 66%

  Player 3  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 77%
```

1. Move the `▸` to the other Joy-Con.
2. Press <kbd>j</kbd> again. To leave it as it was, press <kbd>Esc</kbd>.

They have to be a left one and a right one, and both separate.

### `p`: pair

Makes the controllers of this player remember this computer, so that any button connects them. They have to be connected already: hold **Sync** on them first. It asks before, because [they will no longer wake your console](@/docs/connect.md#the-first-time).

## For everyone

- <kbd>←</kbd> and <kbd>→</kbd> change the vibration, ten by ten. If the game that is running has its own vibration, they change that one.
- <kbd>e</kbd> turns motion for emulators on or off.
- <kbd>a</kbd> chooses whether Padguin starts when you log in.
- <kbd>x</kbd> stops Padguin, turns every controller off and closes the screen. It asks before.

## When it asks

<kbd>p</kbd> and <kbd>x</kbd> write a question that ends in `(y/n)`. Press <kbd>y</kbd> to go on. Any other key cancels.

If something cannot be done, the reason appears in the same place, below the box.

## What is not here

What each button does, the mouse and the settings of each game are changed in [the window](@/docs/window.md) or in the [configuration file](@/docs/config.md). To make a controller vibrate or to turn off only one, use [`find` and `disconnect`](@/docs/commands.md#find-and-disconnect).

The [table with all the keys](@/docs/commands.md#keys-of-the-screen) is with the commands.
