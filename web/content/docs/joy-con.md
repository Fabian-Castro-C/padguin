+++
title = "Joy-Con 2"
description = "Use them together as one gamepad, or split them to play with someone."
weight = 4
[extra]
group = "use"
+++

## Together

Connect a left one and a right one, and they become a single gamepad. Both vibrate, and motion comes from the right one.

## One for each player

{{ <drawing name="sideways-right" alt="A right Joy-Con 2 held sideways, with its rail up" /> }}

Press **Split** in the window, `s` in the terminal, or write:

```sh
sw2pad split
```

Hold each one sideways, **with its rail up**. The stick and motion turn with it, and buttons change jobs:

| On the Joy-Con | Works as |
|---|---|
| The four buttons | A, B, X and Y, by their place |
| SL and SR | L and R |
| L and ZL, or R and ZR | ZL and ZR, the triggers |
| − or + | + |
| Capture or Home | Home |

## Join them again

Press **Join** in the window, or write:

```sh
sw2pad join        # All of them, by pairs
sw2pad join 2 3    # Players 2 and 3
```

In the terminal, choose one, press `j`, choose the other one and press `j` again.

Without numbers, `split` and `join` are also remembered for the next time.

## If one of them disconnects

The other one keeps its place and the way you hold it. When the first one comes back, everything is as it was.
