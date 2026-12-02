# Exploring an expression

The explorer runs an expression and keeps the value every part of it
had, so you can read a dense line of X_eTaL from the inside: what
`v * 2` was before the sum, what each side of a fork gave, how many
times a function's body ran. It is in the live demo (the Explore
button) and in a terminal (`xetal explore FILE`); both show the same
things.

## What it shows

- The text as typed (ASCII) beside the text as rendered (decorated
  and colored, as the editor draws it).
- The expression in focus: its text, its type (as the checker infers
  it before the program runs), the value it had the first time it was
  evaluated, and how many times it was evaluated.
- Every part's value: as a list, each expression under the one it is
  part of, or as the tree, an application's function above its
  arguments and a train drawn by its shape (a fork's middle function
  above the two outer ones, an atop's first above its second).
- The program's output, or the error that stopped it.

The text runs again a moment (300 ms) after you stop typing, within a
budget of 200000 steps, so a long loop cannot freeze it: when the
budget runs out, the values reached so far are shown. A text with an
error keeps the last values that ran, with the error shown beside
them.

## In the live demo

The Explore button opens the file in Explore mode. Type in the box;
the rendered text is under it. Hover over a part of the rendered text
to see its value, click it to select it (click again to clear); click
a value in the list to mark its expression in the text. Tree draws the
values as the tree, where a click on a node selects it. Leave returns
to the editor.

## In a terminal: xetal explore

`xetal explore FILE` explores the file full screen. The cursor's
expression is in focus (the smallest one at the cursor), so moving
through the text moves through the values.

| Key | What it does |
| --- | --- |
| typing, Enter, Backspace, Delete | edit the text; it runs when you pause |
| arrows, Home, End | move the cursor; the focus follows it |
| Tab | to the values and back |
| Up, Down, PageUp, PageDown (in the values) | choose a value; its expression is marked in the text |
| Enter (in the values) | back to the text, at the chosen expression |
| Ctrl-T | the values as the tree, or as a list |
| Esc or Ctrl-Q | quit |

With `--screen` it prints the screen as text after the keys given with
`--keys` (and the pause after them) instead of taking the terminal;
the tests use it:

```bash
xetal explore reg/fixtures/explore/sum.xtl --screen --size 100x24 --keys '<Down><Tab><Down>'
xetal explore reg/fixtures/explore/mean.xtl --screen --size 100x24 --keys '<Down><C-t>'
```

The first moves to the second line, then to its values and down one
(`v * 2`, whose value is `2 4 6`); the second draws the tree of a
fork, the mean of `2 4 9 1`.
