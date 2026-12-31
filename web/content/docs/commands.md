+++
title = "Commands and keys"
description = "Everything that sw2pad can do from the terminal."
weight = 8
[extra]
group = "reference"
+++

## Commands

| Command | What it does |
|---|---|
| `sw2pad` | Opens the screen for the terminal, and starts sw2pad if needed |
| `sw2pad window` | Opens the window |
| `sw2pad start` | Uses controllers as gamepads, in the background |
| `sw2pad stop` | Disconnects every controller and stops |
| `sw2pad autostart on` or `off` | Chooses whether it starts when you log in |
| `sw2pad status` | Shows who is playing |
| `sw2pad pair` | Pairs a controller, so that any button connects it |
| `sw2pad split [PLAYER]` | Uses the Joy-Con of a pair as two gamepads |
| `sw2pad join [PLAYER PLAYER]` | Uses two Joy-Con as one gamepad |
| `sw2pad move PLAYER NUMBER` | Gives a player the number of another one |
| `sw2pad mode MODE [PLAYER]` | Chooses [what games see](@/docs/gamepads.md) |
| `sw2pad find PLAYER` | Makes its controllers vibrate |
| `sw2pad disconnect PLAYER` | Turns its controllers off |
| `sw2pad vibration PERCENT` | Chooses how strong controllers vibrate |
| `sw2pad cemuhook on` or `off` | Chooses whether [emulators](@/docs/emulators.md) can read them |
| `sw2pad config` | Opens the [configuration file](@/docs/config.md) |
| `sw2pad run` | Like `start`, but in this terminal |
| `sw2pad probe [SECONDS]` | Shows what a controller sends and measures its pace |

Without players, `split`, `join` and `mode` apply to everyone, also from now on.

## Keys of the screen

| Key | What it does |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | Choose a player |
| <kbd>&lt;</kbd> <kbd>&gt;</kbd> | Change its number |
| <kbd>m</kbd> | The next gamepad for this player |
| <kbd>M</kbd> | The next gamepad for everyone |
| <kbd>j</kbd> <kbd>s</kbd> | Join or split Joy-Con |
| <kbd>p</kbd> | Pair |
| <kbd>←</kbd> <kbd>→</kbd> | Weaker or stronger vibration |
| <kbd>e</kbd> | Turn motion for emulators on or off |
| <kbd>a</kbd> | Start with your session, or not |
| <kbd>x</kbd> | Stop sw2pad |
| <kbd>q</kbd> | Close the screen. Controllers keep working |
