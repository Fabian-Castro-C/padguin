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

Press **Split** in the window, `s` in the terminal, or write:

```sh
padguin split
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

Press **Join** in the window, or write:

```sh
padguin join        # All of them, by pairs
padguin join 2 3    # Players 2 and 3
```

In the terminal, choose one and press `j`. If there are several that it could join, choose the other one and press `j` again.

Without numbers, the commands are also for the Joy-Con that you connect later, and Padguin remembers it. The window and the terminal only change the ones that you choose.

## If one of them disconnects

The other one keeps its place and the way you hold it. When the first one comes back, everything is as it was.
