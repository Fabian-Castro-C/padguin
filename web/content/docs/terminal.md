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

This starts Padguin if it was stopped, and opens the screen. From here you can change every setting, as with [commands](@/docs/commands.md) or in [the window](@/docs/window.md).

You can close it with <kbd>q</kbd>, <kbd>Esc</kbd> or <kbd>Ctrl</kbd> <kbd>C</kbd>. **Your controllers keep working**, because Padguin stays in the background.

## What you see

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Player 1  PS5 gamepad   B → Cross                              │
│     Joy-Con 2 (L)     ━━━━━━━━━ 100%  133 Hz                     │
│     Joy-Con 2 (R)     ━━━━━━━━━ 66%  132 Hz                      │
│                                                                  │
│   Player 2  Xbox 360 gamepad                                     │
│     Pro Controller 2  ━━━━━━━━━ 55%  133 Hz  not paired          │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   < > reorder   m gamepad   M all   j join   J all
s split   S all   p pair   f find   d disconnect   ←→ vibration
e emulators   a autostart   c settings   x stop   q close
```

| Part | What it says |
|---|---|
| `▸` | The player that you chose. Many keys are for them |
| `Player 1` | Their number, the same as in the lights of the controller |
| `PS5 gamepad` | [What games see](@/docs/gamepads.md) |
| `B → Cross` | What that player is pressing, and [what games see of it](@/docs/gamepads.md#where-each-button-goes). `nothing` means that the gamepad does not have that button, or that you took its job away |
| The bar and the percentage | The battery. It turns red when it is almost empty, and adds `charging` while it charges |
| `133 Hz` | How many readings per second arrive. With less than 100, [the connection is slow](@/docs/troubleshooting.md#the-connection-is-slow) |
| `not paired` | You connected it with Sync, and it does not remember this computer yet |
| `Playing Fall Guys` | The game that is running. It adds `with its own settings` if [you gave it some](@/docs/buttons.md#only-for-one-game) |
| `vibration 80%` | How strong controllers vibrate |
| `emulators on` | [Emulators](@/docs/emulators.md) can read motion. If it is red, another program is using the port |
| `autostart off` | Whether Padguin starts when you log in |

The battery can take a moment to appear. If something fails, such as Bluetooth or the [configuration file](@/docs/config.md), it is written in red above the players.

The lines at the bottom are the keys. In a narrow terminal they take more lines.

## Choose a player

- <kbd>↑</kbd> and <kbd>↓</kbd> move the `▸`.
- <kbd>&lt;</kbd> and <kbd>&gt;</kbd> move the player up or down in the list, which gives them another number. The `▸` goes with them.

## For the chosen player

### `m`: change the gamepad

Goes to the next kind of gamepad: PS5, PS5 with haptics, PS4, Xbox 360, Xbox One, Switch, Switch 2, and PS5 again. It lasts until the player disconnects.

### `s`: split a pair

Each Joy-Con becomes a player. The left one keeps the number.

### `j`: join two Joy-Con

If there is only one that fits, they join right away. If there are several, Padguin waits for you to choose:

```text
▸ Player 1  PS5 gamepad  joining...
    Joy-Con 2 (L)     ━━━━━━━━━ 100%  133 Hz

  Player 2  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 66%  132 Hz

  Player 3  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 77%  133 Hz
```

1. Move the `▸` to the other Joy-Con.
2. Press <kbd>j</kbd> again. To leave it as it was, press <kbd>Esc</kbd>.

They have to be a left one and a right one, and both separate.

### `p`: pair

Makes the controllers of this player remember this computer, so that any button connects them. They have to be connected already: hold **Sync** on them first. It asks before, because [they will no longer wake your console](@/docs/connect.md#the-first-time).

### `f` and `d`: find and disconnect

<kbd>f</kbd> makes their controllers vibrate, so that you know which ones they are. <kbd>d</kbd> turns them off, and does not ask before.

## For everyone

- <kbd>M</kbd> gives everyone the gamepad that comes after the one of the chosen player. It is also for the controllers that you connect later, and Padguin remembers it.
- <kbd>S</kbd> splits every pair of Joy-Con and <kbd>J</kbd> joins them all, also from now on.
- <kbd>←</kbd> and <kbd>→</kbd> change the vibration, ten by ten. If the game that is running has its own vibration, they change that one.
- <kbd>e</kbd> turns motion for emulators on or off.
- <kbd>a</kbd> chooses whether Padguin starts when you log in.
- <kbd>x</kbd> stops Padguin, turns every controller off and closes the screen. It asks before.

## Every setting

Press <kbd>c</kbd> to see them, and <kbd>Esc</kbd> to go back to the players.

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Settings for                     Every game                    │
│   Vibration                        80%                           │
│   On an Xbox gamepad, A is A       off                           │
│                                                                  │
│ Mouse                                                            │
│   A Joy-Con on a table is a mouse  on                            │
│   Speed on a table                 1                             │
│   Turning moves the pointer        off                           │
│   Speed when turning               1                             │
│                                                                  │
│ Padguin                                                          │
│   Emulators can read motion        on                            │
│   Port for emulators               26760                         │
│   Gamepad for everyone             PS5                           │
│   Joy-Con                          join on their own             │
│   Start when you log in            off                           │
│   Configuration file               ~/.config/padguin/config.toml │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   ←→ change   Enter write   Backspace as usual
PgUp PgDn page   Esc back   q close
```

Below there are two more lists: what [each button](@/docs/buttons.md) does, and what those of a Joy-Con do [on a table](@/docs/mouse.md#change-its-buttons).

| Key | What it does |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | Choose a setting. <kbd>PgUp</kbd> and <kbd>PgDn</kbd> go ten by ten |
| <kbd>←</kbd> <kbd>→</kbd> | Go to the previous value or to the next one |
| <kbd>Enter</kbd> | Write the value: a number, the name of a button or that of a game. If there is nothing to write, it is like <kbd>→</kbd> |
| <kbd>Backspace</kbd> | Go back to what is usual |

- **While you write**, what you can put is next to it. <kbd>Enter</kbd> saves it and <kbd>Esc</kbd> leaves it as it was.
- **On `Configuration file`**, <kbd>Enter</kbd> opens [the file](@/docs/config.md) with the editor of your `VISUAL` or `EDITOR` variable.

### Only for one game

1. On `Settings for`, press <kbd>→</kbd> until you see the game. The one that is running is there, and those that already have settings.
2. If it is not there, press <kbd>Enter</kbd> and write [its name](@/docs/buttons.md#only-for-one-game).
3. Change what you want. What says `as always` is the same as for every game.

To forget all of its settings, press <kbd>Backspace</kbd> on `Settings for`. It asks before.

## When it asks

Some keys write a question that ends in `(y/n)`. Press <kbd>y</kbd> to go on. Any other key cancels.

If something cannot be done, the reason appears in the same place, below the box.

The [table with all the keys](@/docs/commands.md#keys-of-the-screen) is with the commands.
