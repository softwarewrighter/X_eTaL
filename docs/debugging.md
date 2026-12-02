# Debugging X_eTaL programs

`xetal dap` is a debugger for X_eTaL programs that any editor speaking
the Debug Adapter Protocol (DAP) can drive: VS Code, Emacs (dape or
dap-mode) and Neovim (nvim-dap). It stops at statements, keeps
breakpoints by file and line (with a condition, a hit count, or both),
shows the call stack, each scope's variables (an array opens a page of
rows at a time) and watches, and travels back in time: **Step Back**
goes to the statement before, **Reverse Continue** to the breakpoint
hit before, and stepping forward again reaches the same states.

The editor starts `xetal dap` and talks to it on its standard input and
output. A launch configuration names the file and, optionally:

| Field | Means |
| ----- | ----- |
| `program` | the `.xtl` file to debug |
| `seed` | the seed `r_oll!` draws from (the same seed, the same run) |
| `stopOnEntry` | stop before the first statement (otherwise run to the first breakpoint) |
| `input` | the lines the program reads with `[]R_EAD`, in order |

Output the program prints appears in the editor's debug console, once:
stepping back and forward again does not print it twice. A file the
program wrote stays written when you step back over the write; the
console says which.

## In the terminal: xetal debug

`xetal debug FILE` is the same debugger full screen in a terminal,
with no editor: the source on the left (the stop's line marked `>`,
breakpoints `*`, the cursor's line reversed), the program's output or
the array viewer below it, and the stack, variables, watches and
breakpoints on the right.

| Key | Does |
| --- | ---- |
| F5 or `c` | continue to the next breakpoint |
| F10 or `n` | step over (the next statement here or outside) |
| F11 or `s` | step in (each application, then into the call) |
| Shift-F11 or `o` | step out of this call |
| Shift-F5 or `b` | step back to the statement before |
| `r` | reverse continue, to the breakpoint hit before |
| F9 or Space | a breakpoint on the cursor's line, or off again |
| Up, Down, PageUp, PageDown, Home, End | move the cursor |
| Tab | the source as written, rendered (decorated), or expanded (a file with macro calls) |
| `w` | type a watch, Enter adds it, Escape drops it; `x` removes the last |
| `v` | the viewer on the last watch (or the first array among the variables): a grid, then slices, then closed |
| `q` | quit |

`--seed N` sets the seed `r_oll!` draws from, and `--input LINE`
(once per line) gives the lines the program reads with `[]R_EAD`.
`--screen --keys KEYS --size COLSxROWS` prints the screen after the
keys, as `xetal edit --screen` does (`<F10>`, `<S-F5>`, `<Tab>`, a
letter for itself), which the goldens use:

```
xetal debug reg/fixtures/debug/double.xtl --screen --size 100x20 --keys 'nn<F11><F11>'
```

## In the live demo

The live demo's **Debug** button opens the same debugger on the file
being edited, in the page. Each button shows its key:

| Button | Key | What it does |
| --- | --- | --- |
| Continue | F5 or c | to the next breakpoint |
| Over | F10 or n | the next statement here or outside |
| In | F11 or s | each application, then into the call |
| Out | Shift-F11 or o | out of this call |
| Back | Shift-F5 or b | the statement before |
| Reverse | r | back to the breakpoint hit before |
| Restart | Shift-R | the program again from its start, its breakpoints and watches kept |
| Clear (above the output) | Shift-L | clear the output shown |
| Source... | | debug other code: type it, paste it or upload a file |

The source is shown rendered (decorated and colored by token, as the
editor's Rendered pane draws it), with As written a tab away, and a
file with macro calls has an Expanded tab. A click in the source's
margin sets or clears a breakpoint. Beside the source are the stack,
the variables, the watches (type an expression in the box, Enter) and
the breakpoints; below it the program's output, kept at its newest
line, and the viewer, which draws the last watch (or the first array
among the variables) as a grid, slices or a block of cubes, colored by
magnitude if asked. The dividers between the panes resize them, as in
the editor (double-click one to reset it).

Source... opens a dialog holding the program being debugged: edit it,
Clear it and type or paste another, Paste the clipboard's text (the
browser may ask first), or Upload a file from your computer; Debug
starts it from its first statement. The editor's file is not changed.
Help lists the keys; Leave returns to the editor.

## VS Code

The extension is in `editors/vscode`:

```bash
cd editors/vscode
npx @vscode/vsce package
code --install-extension xetal-0.1.0.vsix
```

With `xetal` on the PATH (or the setting `xetal.path`), open an `.xtl`
file and press F5. A `launch.json` entry:

```json
{
  "type": "xetal",
  "request": "launch",
  "name": "Debug this X_eTaL file",
  "program": "${file}",
  "seed": 1
}
```

Step Back and Reverse Continue appear in the debug toolbar.

## Emacs

With [dape](https://github.com/svaante/dape) (Emacs 29 or later) and
`xetal-mode` (`docs/emacs/`):

```elisp
(with-eval-after-load 'dape
  (add-to-list 'dape-configs
               '(xetal
                 modes (xetal-mode)
                 command "xetal"
                 command-args ("dap")
                 :type "xetal"
                 :request "launch"
                 :program dape-buffer-default
                 :seed 1)))
```

Then `M-x dape RET xetal RET`. dape's `dape-step-back` and
`dape-reverse-continue` travel back (it shows them because the adapter
says it supports stepping back).

With [dap-mode](https://github.com/emacs-lsp/dap-mode):

```elisp
(require 'dap-mode)
(dap-register-debug-provider
 "xetal"
 (lambda (conf)
   (plist-put conf :dap-server-path '("xetal" "dap"))
   conf))
(dap-register-debug-template
 "X_eTaL: this file"
 (list :type "xetal" :request "launch" :name "X_eTaL"
       :program nil :seed 1))
```

`:program nil` takes the current buffer's file in dap-mode's templates;
give a path to debug another.

## Neovim

With [nvim-dap](https://github.com/mfussenegger/nvim-dap):

```lua
local dap = require("dap")
dap.adapters.xetal = { type = "executable", command = "xetal", args = { "dap" } }
dap.configurations.xetal = {
  { type = "xetal", request = "launch", name = "Debug this file",
    program = "${file}", seed = 1 },
}
vim.filetype.add({ extension = { xtl = "xetal", xtlm = "xetal" } })
```

`:lua require("dap").step_back()` and `require("dap").reverse_continue()`
travel back.

## What it answers

`initialize`, `launch`, `setBreakpoints` (with `condition` and
`hitCondition`: `3` or `>= 3`, `== 3`, `> 3`, `% 3`), `configurationDone`,
`threads` (one), `stackTrace`, `scopes` (Locals, Top level, Libraries),
`source` (a macro expansion's text, by its reference),
`variables` (paged with `start` and `count`), `evaluate` (watches and
hovers; a watch may not call a `!` function or a system name, and may
read a variable such as `count!`), `next`, `stepIn`, `stepOut`,
`continue`, `stepBack`, `reverseContinue`, `pause` and `disconnect`; and
`xetal/runTo` with a `step` (the transition count), to go to any point
of the run; and `xetal/visualize` (the array viewer, below). Events: `initialized`, `stopped`, `output`, `exited`,
`terminated`.

`xetal dap --lines` reads and writes one JSON message a line instead of
the protocol's `Content-Length` headers, which makes a session easy to
write down: the golden `dap-session` is one (its requests are
`reg/fixtures/dap/session.jsonl`).

## Code a macro wrote

A macro call (an Equations `e:e_q<`, a pipeline) is replaced by its
expansion before the program runs, and the debugger steps through the
expansion as it steps through the file. A file with macro calls has a
second source, `FILE (expanded)`: its text after expansion, the same
text `xetal expand FILE` prints. A stop inside a call is shown there,
at its line in the expansion, and the frame's name says where the call
was written (`main (at t.xtl:3)`); the editor opens the expansion by
its source reference. Breakpoints may be set on its lines as on the
file's: a pipeline whose stages are statements of the expansion stops
at each stage, where a watch or hover shows the value so far. A
breakpoint on the call's own line in the file still stops at the call.

## The array viewer

`xetal/visualize` draws a value as text and as SVG. It takes a
variable's `variablesReference` or an `expression`, and:

| Argument | Meaning |
| -------- | ------- |
| `view` | `grid` (the default), `slices` or `cubes` |
| `top`, `left`, `rows`, `cols` | the window onto a matrix: its first row and column, and a page of each (20 by 10 by default) |
| `axis` | the axis a rank-3 value is sliced along |
| `highlight` | which slice of the cubes is filled |
| `heat` | color cells by magnitude: white to red, or blue through white to red when values cross zero |
| `fixed` | an index for each leading axis beyond the view's rank, so a rank-5 value is seen as slices of three axes |
| `file` | also write the SVG to a file and give its `path` (for a client that cannot show SVG) |

The grid's text says which rows and columns of how many it shows,
then the column indices and each row after its index:

```
rows 0..1 of 3, columns 0..2 of 4
   0 1 2
0  1 2 3
1  5 6 7
```

The slices are matrices side by side under `axis A = k`; the cubes are
a block with one slice filled and the others outlined. A tuple, a box
or a function has no grid: open it in Variables instead. In VS Code,
right-click an array in Variables and choose X_eTaL: Visualize Array.
