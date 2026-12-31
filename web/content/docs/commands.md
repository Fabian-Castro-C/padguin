+++
title = "Commands and keys"
description = "Everything that sw2pad can do from the terminal."
weight = 10
[extra]
group = "reference"
+++

## Commands

| Command | What it does |
|---|---|
| `sw2pad` | Opens [the screen in the terminal](@/docs/terminal.md), and starts sw2pad if needed |
| `sw2pad window` | Opens [the window](@/docs/window.md) |
| `sw2pad start` | Uses controllers as gamepads, in the background |
| `sw2pad stop` | Disconnects every controller and stops |
| `sw2pad autostart on` or `off` | Chooses whether it starts when you log in |
| `sw2pad status` | Shows who is playing |
| `sw2pad pair` | Pairs a controller, so that any button connects it |
| `sw2pad split [PLAYER]` | Uses the Joy-Con of a pair as two gamepads |
| `sw2pad join [PLAYER PLAYER]` | Uses two Joy-Con as one gamepad |
| `sw2pad move PLAYER NUMBER` | Gives a player the number of another one |
| `sw2pad mode MODE [PLAYER]` | Chooses [what games see](@/docs/gamepads.md) |
| `sw2pad find PLAYER [PERCENT]` | Makes its controllers vibrate |
| `sw2pad disconnect PLAYER` | Turns its controllers off |
| `sw2pad vibration PERCENT` | Chooses how strong controllers vibrate |
| `sw2pad cemuhook on` or `off` | Chooses whether [emulators](@/docs/emulators.md) can read them |
| `sw2pad config` | Opens the [configuration file](@/docs/config.md) |
| `sw2pad run` | Like `start`, but in this terminal |
| `sw2pad probe [SECONDS]` | Shows what a controller sends and measures its pace |
| `sw2pad help` | Shows this list |

- **In capitals**, what you have to fill in. `PLAYER` is a number that `sw2pad status` shows, and also the lights of the controller.
- **Between brackets**, what you can leave out. Do not write the brackets.

Without players, `split`, `join` and `mode` apply to everyone, also from now on.

Commands that change something answer with who is playing after the change, like `status` does.

## Start and stop

```sh
sw2pad start
sw2pad stop
```

`start` leaves sw2pad in the background, so you can close the terminal. `stop` turns every controller off.

```sh
sw2pad autostart on
```

With `on`, sw2pad starts every time you log in. It does not start it now. With `off`, you start it yourself.

```sh
sw2pad run
```

`run` does the same as `start`, but stays in this terminal and tells what happens: who connects, who leaves and what fails. Press <kbd>Ctrl</kbd> <kbd>C</kbd> to stop it. Only one sw2pad can run at a time.

## See who is playing

```sh
sw2pad status
```

```text
  Player 1 (PS5): Joy-Con 2 (L) 100% + Joy-Con 2 (R) 66%
  Player 2 (Xbox 360): Pro Controller 2 55%
```

Each line has the player, the gamepad that games see, and their controllers with their battery. Above them there can be other lines, only when there is something to say:

| Line | What it means |
|---|---|
| `Problem: …` | Something does not work, such as Bluetooth or a mistake in the configuration file |
| `Playing Fall Guys` | The game that is running. It adds `with its own settings` if the file has some for it |
| `Vibration at 60%` | It is not all the way up |
| `Emulators cannot read motion` | You turned it off, or another program is using its port |

## Pair a controller

```sh
sw2pad pair
```

```text
The controller will stop waking the console it is paired with.
To use it there again, pair it again from the console.

Hold Sync on the controller until its lights sweep...
Paired. From now on, any button connects it.
```

It works whether sw2pad is running or not, and waits for up to a minute. If you had already connected controllers with Sync, it pairs all of those right away. Each controller remembers it until you pair it with another device.

## Split, join and move

| Example | What it does | Until when |
|---|---|---|
| `sw2pad split` | Splits every pair | It is remembered |
| `sw2pad split 1` | Splits only player 1 | Until one of the two connects again |
| `sw2pad join` | Joins every left one with a right one | It is remembered |
| `sw2pad join 2 3` | Joins only players 2 and 3 | Until both disconnect |
| `sw2pad move 3 1` | Makes player 3 the first one | Until they disconnect |

```text
$ sw2pad split 1
  Player 1 (PS5): Joy-Con 2 (L) 100%
  Player 2 (PS5): Pro Controller 2 55%
  Player 3 (PS5): Joy-Con 2 (R) 66%
```

- **When you split**, the left one keeps the number and the right one gets the first free one.
- **When you join**, the pair keeps the lower number.
- **When you move**, those in between make room. Everyone keeps the kind of gamepad that they chose.

## Choose what games see

```sh
sw2pad mode xbox
sw2pad mode xbox 2
```

The modes are `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` and `switch2`: [which one to choose](@/docs/gamepads.md#which-one-to-choose).

- **For everyone**, it is also for the controllers that you connect later, and sw2pad remembers it for the next time.
- **For one player**, it lasts until their controllers disconnect.

Games see that the old gamepad is unplugged and that a new one arrives, so it is better to change it before you open them.

## Find and disconnect

```sh
sw2pad find 1
sw2pad find 1 40
sw2pad disconnect 2
```

`find` makes the controllers of a player vibrate for a moment, to know which ones they are. You can say how hard, from 0 to 100. It works even if you turned the vibration of games off.

`disconnect` turns them off. To use them again, press any button on them, or hold Sync if they are not paired.

## Change the vibration

```sh
sw2pad vibration 60
```

It goes from `0`, which turns it off, to `100`. sw2pad writes it in the [configuration file](@/docs/config.md). If the game that is running has its own vibration there, it changes that one, and the rest stay as they were.

## Let emulators read motion

```sh
sw2pad cemuhook off
```

Turns it `on` or `off` for every game, and writes it in the configuration file. The port can only be changed [in the file](@/docs/config.md) or in the window. [How to set up an emulator](@/docs/emulators.md).

## Open the settings

```sh
sw2pad window
sw2pad config
```

`window` opens [the window](@/docs/window.md). This terminal is busy until you close it, but controllers do not depend on it.

`config` writes where the [configuration file](@/docs/config.md) is, creates it with examples if it does not exist, and opens it with the editor of your `VISUAL` or `EDITOR` variable. If you have none, it only says where it is. To choose one for this time:

```sh
EDITOR=nano sw2pad config
```

## Measure a controller

```sh
sw2pad stop
sw2pad probe 10
```

It shows each button that you press for 20 seconds, or for as many as you write, from 1 to 3600. It ends with the sticks, the motion and the pace:

```text
Reports: 133.4 Hz | gap median 8.0 ms, p99 15.0 ms, max 24.0 ms
```

- **Reports** is how many times per second the controller speaks. About 133 is right.
- **Gap** is the time between one and the next: the usual one, the one that 99 of every 100 stay under, and the longest.

It is not the whole delay until you see it in a game. sw2pad has to be stopped, because otherwise it takes the controller.

## When a command fails

It writes what happened after `Error:`. These are the usual ones:

| Message | What to do |
|---|---|
| `sw2pad is not running` | Start it with `sw2pad start`. `status`, `split`, `join`, `move`, `mode`, `find`, `disconnect`, `vibration` and `cemuhook` need it |
| `sw2pad is running and takes every controller` | Stop it before `probe`, with `sw2pad stop` |
| `sw2pad is already running` | You do not need `run`: it is in the background |
| `it is running in a terminal` | Someone used `sw2pad run`. Press <kbd>Ctrl</kbd> <kbd>C</kbd> there |
| `it did not start` | See why with `journalctl --user -u sw2pad` |
| `there is no such player` | Look at the numbers with `sw2pad status` |
| `can only join a left and a right Joy-Con` | Choose a left one and a right one, both separate |
| `that player does not have joined Joy-Con` | There is nothing to split |
| `no controller found` | Hold Sync until the lights sweep, and try again |
| `pairing needs the link helper` | [Give sw2pad its permissions](@/docs/install.md#give-it-permissions) |
| `cannot use /dev/uhid`, or `virtual USB ports` | The same: that gamepad needs them |
| `config.toml has a mistake` | `sw2pad status` says in which line. Fix it with `sw2pad config` |

If you write a command that does not exist, or a number that does not fit, you get the list of commands instead.

For scripts, sw2pad ends with `0` if it went well, `1` if it could not do it and `2` if the command was wrong. Errors go to the standard error.

## Keys of the screen

What each one does, step by step, is in [the screen in the terminal](@/docs/terminal.md).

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
