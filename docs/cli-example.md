# A command-line program: head.xtl

How to write an X_eTaL program that runs in a terminal like any other
command: it takes flags and a file name, prints its result, and says
how to use it. The example is `demos/cli/head.xtl`, a small `head`:
the first N lines of a file, 10 when N is not given.

## Running a program as a command

Start the file with a shebang line and make it executable:

```
#!/usr/bin/env xetal
```

```bash
chmod +x demos/cli/head.xtl
```

With `xetal` on your `PATH` (`just build`, then add `target/release`
to `PATH`, or link `target/release/xetal` into a directory on it), the
program runs by its name:

```bash
demos/cli/head.xtl -3 notes.txt
```

That is the same as either of these:

```bash
xetal demos/cli/head.xtl -3 notes.txt
xetal run demos/cli/head.xtl -3 notes.txt
```

## The program's arguments: `[]ARGS`

`[]ARGS` holds the words given after the program's file, in order and
exactly as typed, each a boxed text. For the command above it is the
two boxes `-3` and `notes.txt`.

- Every word after the file is the program's, even one that looks like
  an option of xetal's (`--seed`, `--help`) or `--`. Options for
  xetal itself go before the file:
  `xetal run --seed 3 demos/cli/head.xtl -3 notes.txt`.
- Without a file (`xetal eval -e`, the REPL, the live demo) `[]ARGS`
  is empty, so a program reads it without checking first.
- A word that is not UTF-8 stops the run before it starts.

Taking the words apart (which are flags, which is the file) is the
program's work, done with ordinary array functions, as below.

## head.xtl

```
#!/usr/bin/env xetal
## head.xtl: print the first lines of a file, as head(1) does.
##
##     head.xtl [-N] FILE     the first N lines of FILE (10 without -N)
##     head.xtl -h | --help   this usage
##
## FILE is required: this program does not read standard input.

## The text printed for -h or --help, and on stderr for a mistake.
usage := "usage: head.xtl [-N] FILE  (the first N lines of FILE, 10 by default)"

## u:d_ash? b: 1 when the boxed word b starts with "-".
u:d_ash? := { b -> (f_irst "-") = f_irst d_isclose b }

## u:h_elp? w: 1 when -h or --help is among the words w.
u:h_elp? := { w -> 0 < '+ r_/ ((e_nclose "-h") = w) + (e_nclose "--help") = w }

## u:c_ount w: N from the first -N among the words w; 10 without one.
u:c_ount := { w ->
  o := (w_here 'u:d_ash? e_ach w) s_elect w
  0 = t_ally o ? 10
  f_loor f_irst n_umbers 1 d_rop d_isclose f_irst o
}

## u:h_ead (n, t): the first n lines of the text t, without the last
## line's newline; all of t when it has n lines or fewer.
u:h_ead := { n t ->
  0 = t_ally t ? t
  e := w_here t = f_irst "\n"
  n >= t_ally e ? (n_eg (f_irst "\n") = (t_ally t) s_elect t) d_rop t
  ((n s_elect e) - 1) t_ake t
}

## u:m_ain w: the usage for -h or --help, else the head of the one
## file the words name; any other use is a mistake.
u:m_ain := { w ->
  u:h_elp? w ? usage
  f := (w_here n_ot 'u:d_ash? e_ach w) s_elect w
  1 != t_ally f ? []P_ANIC usage
  (u:c_ount w) u:h_ead []N_GET d_isclose f_irst f
}

u:m_ain []ARGS
```

## How it works

Every function here is the program's own, defined in the file above
it: the `u:` prefix is a program's namespace for its functions (a
library's exports are `l:`). Nothing is imported.

- `u:d_ash?` looks at one boxed word: `d_isclose` opens the box,
  `f_irst` takes its first character, and it is compared with the
  first (only) character of `"-"`.
- `u:h_elp?` compares every word with the boxed `-h` and the boxed
  `--help` (`=` between a box and a list of boxes gives 1 where they
  match), adds the two, and sums: more than 0 means one is there.
- `u:c_ount` keeps the words that start with a dash (`'u:d_ash? e_ach
  w` marks them, `w_here` gives their positions, `s_elect` takes
  them). None: 10. Otherwise it drops the dash from the first and
  reads the rest as a number (`n_umbers` gives a Float, `f_loor` an
  Int).
- `u:h_ead` finds the newlines (`w_here t = f_irst "\n"`). With n
  lines or more it takes the text up to the n-th newline; with fewer
  it gives the whole text, its final newline dropped so nothing blank
  is printed after it.
- `u:m_ain` decides: help first (wherever `-h` is among the words),
  then exactly one word that is not a flag must be left, the file.
  `[]N_GET` reads it; a missing file is its error. A mistake is
  `[]P_ANIC usage`: the usage on standard error and exit status 1.
- The last line runs it on `[]ARGS`; its value is printed.

## What it does

With a 15-line file (`reg/fixtures/args/fifteen.txt`; each case is a
golden, `reg/cli-head-*`):

| Command | Prints | Exit |
| ------- | ------ | ---- |
| `head.xtl fifteen.txt` | lines 1 to 10 | 0 |
| `head.xtl -3 fifteen.txt` | lines 1 to 3 | 0 |
| `head.xtl -20 fifteen.txt` | all 15 lines | 0 |
| `head.xtl --help`, `head.xtl -3 -h fifteen.txt` | the usage | 0 |
| `head.xtl -3` | `error[panic]: usage: ...` on standard error | 1 |
| `head.xtl nope.txt` | `error[io]: []N_GET: nope.txt: No such file ...` | 1 |

## Limits of this example

- The file is required; standard input is not read.
- `-0` and a flag that is not a number (`-x`) stop with an error from
  `s_elect` or `n_umbers`, not with the usage.
- A mistake's message starts with `error[panic]:`, since `[]P_ANIC` is
  how a program ends with status 1.
- An empty file prints one empty line.
