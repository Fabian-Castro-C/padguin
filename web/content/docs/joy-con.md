+++
title = "Joy-Con 2"
description = "Use them together as one gamepad, or split them to play with someone."
weight = 6
[extra]
group = "use"
+++

## Together

Connect a left one and a right one, and they become a single gamepad. Both vibrate, and motion comes from the right one.

## One for each player

{{ <drawing name="sideways-right" alt="A right Joy-Con 2 held sideways, with its rail up" /> }}

Press **Split** in the window, `s` in the terminal, or write the number of the player:

```sh
padguin split 1
```

The left one keeps the number of the player, and the right one gets the first free number.

Hold each one sideways, **with its rail up**. The stick and motion turn with it, and buttons change jobs:

| On the Joy-Con | Works as |
|---|---|
| The four buttons | A, B, X and Y, by their place |
| SL and SR | L and R |
| L and ZL, or R and ZR | ZL and ZR, the triggers |
| − or + | + |
| Capture or Home | Home |
| C, on the right one | C |
| Pressing the stick | Pressing the left stick |

## Join them again

Press **Join** in the window, or write the numbers of the players:

```sh
padguin join 2 3
```

In the terminal, choose one and press `j`. If there are several that it could join, choose the other one and press `j` again.

## All of them, also from now on

Joy-Con join on their own when you connect them. To keep them separate, you do not have to split them each time:

| | Keep them separate | Join them |
|---|---|---|
| In the window | Turn off **Join Joy-Con on their own** in the **Settings** | Turn it on |
| In the terminal | `S` | `J` |
| With a command | `padguin split` | `padguin join` |

It changes the ones that are connected and those that you connect later, and Padguin remembers it.

## If one of them disconnects

The other one keeps its place and the way you hold it. When the first one comes back, everything is as it was.
