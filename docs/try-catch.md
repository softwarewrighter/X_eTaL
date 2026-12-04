# Try and catch: signals and traps

X_eTaL has no `try` statement. An error is raised by a built-in
(`[]S_IGNAL`), caught by a built-in (`[]T_RAP`), and the handler
answers what happens next. System macros (`t_ry<`, `c_atch<`, ...)
write the same built-ins more briefly. This page shows both, then
works through a program that must never fail on bad input.

Every example here runs: those from the reference are checked with
it (`docs/reference.md`, "Errors caught"), and the program at the end
is `demos/cli/greet.xtl`, whose runs are pinned by a golden.

## Raising an error

| Built-in | What it does | When to use it |
| -------- | ------------ | -------------- |
| `"code" []S_IGNAL "message"` | Stops with `error[code]: message`. The code is lowercase letters, digits and hyphens. | A failure the program expects and may catch: bad input, a missing file. |
| `[]P_ANIC "message"` | Stops with `error[panic]: message`. | A bug: something that should not happen. Not for input. |
| `value []W_ARN "code" "message"` | A warning: an error a handler may go on from, with `value`. | A problem a caller may choose to ignore. |

Uncaught, each ends the program with the message on standard error
and exit status 1.

```
      "too-wide" []S_IGNAL "the grid is at most 9 wide"
error[too-wide]: the grid is at most 9 wide
```

## Catching an error: `[]T_RAP`

`body []T_RAP handler` runs the body, a function of `@`. If it stops
with an error, the handler, a function of the error `e`, runs and
answers an outcome:

| Answer | What happens |
| ------ | ------------ |
| `[]R_ECOVER v` | The trap's value is `v`, of the body's type. |
| `[]H_ALT e` | The error goes on as it was, to an outer trap or out of the program. |
| `[]R_ETRY e` | The body runs again (at most 1000 times). |
| `[]C_ONTINUE e` | For a warning: go on from where it was raised, with its value. |

```
      '{ @ -> "mine" []S_IGNAL "oops" } []T_RAP '{ e -> []R_ECOVER []E_CODE e }
mine
      '{ @ -> 1 + 2 } []T_RAP '{ e -> []R_ECOVER 0 }
3
```

A handler reads the error with `[]E_CODE e` (the code), `[]E_MESSAGE
e` (the message) and `[]E_WHERE e` (where it was raised). To handle
one kind of error and pass the rest on, test the code and halt
otherwise:

```
      '{ @ -> "a" []S_IGNAL "b" } []T_RAP '{ e -> ([]E_CODE e) m_atch "io" ? []R_ECOVER 1; []H_ALT e }
error[a]: b
```

## Cleanup: `[]E_NSURE`

`body []E_NSURE cleanup` runs the cleanup whether the body gave a
value or stopped with an error. Its value is the body's, or the error
goes on after the cleanup.

```
      '{ @ -> p_rint! 1; 2 } []E_NSURE '{ @ -> p_rint! "cleaned" }
1
cleaned
2
```

## The macros

The system macros write the built-ins above. Their arguments are code
strings (`c"..."`), so a string inside one is quoted again.

| Macro | Writes |
| ----- | ------ |
| `c"body" t_ry< c"handler"` | `'{ @ -> body } []T_RAP '{ e -> handler }`, the error named `e` |
| `"io empty" c_atch< "outcome"` (in a handler) | the outcome when the code is `io` or `empty`, else `[]H_ALT e` |
| `c"body" f_inally< c"cleanup"` | `[]E_NSURE` |
| `@ r_ecover< "v"` | `[]R_ECOVER (v)` |
| `@ r_etry< @`, `@ h_alt< @`, `@ c_ontinue< @` | `[]R_ETRY e`, `[]H_ALT e`, `[]C_ONTINUE e` |

`xetal expand FILE` shows what a program's macros wrote, and `xetal
doc lib/System.xtlm` shows each macro with an example that runs.

## Worked example: bad input that never fails

A program takes exactly one word. `go` prints `Hi`; `-h` or `--help`
prints `help`; anything else (no word, two words, `GO`, `-x`) prints
`usage`. It must never crash, panic or exit with an error.

`demos/cli/greet.xtl`:

```
#!/usr/bin/env xetal
## greet: "go" prints Hi, -h or --help prints help, anything else
## prints usage. Bad input is signaled where it is found and trapped
## once, at the top: the program never stops with an error.

## The one word given; any other count signals "usage".
u:w_ord := { args ->
  1 != t_ally args ? "usage" []S_IGNAL "expected exactly one word"
  d_isclose f_irst args
}

## What the word asks for: "Hi" or "help"; anything else signals
## "usage".
u:a_nswer := { w ->
  w m_atch "go" ? "Hi"
  (w m_atch "-h") | w m_atch "--help" ? "help"
  "usage" []S_IGNAL "unknown word"
}

## The answer, or "usage" when the input was bad. Only the "usage"
## error is recovered; any other error (a bug) goes on as it was.
out := '{ @ -> u:a_nswer u:w_ord []ARGS } []T_RAP '{ e -> ([]E_CODE e) m_atch "usage" ? []R_ECOVER "usage"; []H_ALT e }
out
```

How it works:

- **Signal where the problem is found.** `u:w_ord` checks the number
  of words and `u:a_nswer` checks the word. Each raises the same code,
  `usage`, on bad input. In a function, `cond ? value` returns early,
  so each check is one line and the good path needs no else.
- **The words.** `[]ARGS` holds the words after the program's file,
  each a boxed text. Only once there is exactly one does `d_isclose
  f_irst args` unbox it, so nothing indexes past the end. `m_atch`
  compares exactly: `GO`, `gone` and `"go "` do not match.
- **Trap once, at the top.** The trap runs the whole program's work.
  Its handler recovers the `usage` error with the text `usage`, so
  bad input prints `usage` like any answer. Any other error is halted,
  so a bug in the program still shows as an error instead of being
  reported as bad input.

The runs (`reg/cli-greet.out`):

| Input | Prints | Exit status |
| ----- | ------ | ----------- |
| `go` | `Hi` | 0 |
| `-h`, `--help` | `help` | 0 |
| no word, `go go`, `GO`, `-x`, `gone`, `"go "` | `usage` | 0 |

Nothing is written to standard error in any of them.

The same trap written with the macros, `demos/cli/greet-try.xtl`
(the functions are the same):

```
c"u:a_nswer u:w_ord []ARGS" t_ry< c#""usage" c_atch< "@ r_ecover< \"\\\"usage\\\"\"""#
```

`xetal expand` shows it is the trap above. Because the value
recovered is a string inside two macro arguments, its quotes are
escaped twice; when a handler gives back a string, the plain
`[]T_RAP` form is the easier one to read.

## Exiting with a status: `[]E_XIT`

A command-line tool usually reports bad usage on standard error and
exits with a status of its own (2, by the shell's convention), so a
script can tell it from success (0) and from failure (1). `[]E_XIT n`
stops the program with status n, 0 to 255.

An exit is not an error:

- It prints nothing of its own; `xetal` exits with n. The REPL and the
  live demo show `exit n`.
- No `[]T_RAP` handler sees it, so a trap cannot recover from it.
- It unwinds as an error does, so `[]E_NSURE` (and `f_inally<`)
  cleanups still run.
- A status outside 0 to 255 is `error[bad-exit]`.

`demos/cli/greet-exit.xtl` is greet as such a tool. Its functions are
greet's; only the handler differs, writing the usage with `[]E_RR` and
exiting with status 2:

```
## Usage on standard error, then exit status 2: never a value.
u:u_sage := { @ ->
  _ := []E_RR "usage: greet go | -h | --help"
  []E_XIT 2
}

## The answer; on bad input ("usage"), the usage and status 2. Any
## other error (a bug) goes on as it was.
out := '{ @ -> u:a_nswer u:w_ord []ARGS } []T_RAP '{ e -> ([]E_CODE e) m_atch "usage" ? u:u_sage @; []H_ALT e }
out
```

`[]E_XIT` never gives a value (its type ends in Never), so it stands
where the handler's outcome is expected. The runs
(`reg/cli-greet-exit.out` and `.err`):

| Input | Standard output | Standard error | Exit status |
| ----- | --------------- | -------------- | ----------- |
| `go` | `Hi` | | 0 |
| `-h`, `--help` | `help` | | 0 |
| no word, `go go`, `GO`, `-x` | | `usage: greet go \| -h \| --help` | 2 |

## Guidelines

- Raise a signal with a code of its own for each kind of expected
  failure (`usage`, `io`, `not-found`), where it is detected.
- Catch at a boundary (the top of the program, a request, a file),
  not around every call.
- Recover only the codes the handler knows; `[]H_ALT e` for the rest,
  so bugs are not hidden.
- Keep `[]P_ANIC` for bugs. A user's input is never a reason to panic.
- A tool that should exit with status 1 on bad usage can leave the
  signal uncaught: the program then stops with `error[usage]: ...` on
  standard error and status 1, which a shell script can test. For
  another status, catch it and `[]E_XIT` (above).
- `[]E_XIT` is for the end of a program, not for errors: a function
  that may fail signals, and the top decides whether to exit.

## See also

- `docs/reference.md`, "Errors caught": every built-in here, with its
  type.
- `docs/lang-choices.md` ER1 to ER5: the decisions behind signals,
  traps, warnings, the macros and exits.
- `docs/cli-example.md`: a command-line program with flags and a
  usage message, `demos/cli/head.xtl`.
