# Functions that change a global

A function in X_eTaL keeps its names to itself. Binding a name inside
a function always makes a local, even when a global of the same name
exists. So a function changes a global only when the global is named
with a prefix, `h:n!`, at the top of the file and inside the function.
This page shows the right way and the wrong way side by side, the
error and the lints that point at the wrong way, and the alternative
of having no global at all.

Every example here is a file in `reg/fixtures/globals/`, and its run
and its lints are pinned by goldens (`reg/globals-run`,
`reg/globals-lint`, `reg/globals-fix`, `reg/lint-same-global`).

## The rule

- **Reading needs no mark.** A function reads a global by its name:
  `{ x -> n! + x }` reads the global `n!`.
- **Binding makes a local.** Inside a function, `n! := ...` declares
  the function's own `n!`, whatever the file holds. A function means
  the same thing whether or not a global is added above it.
- **Changing a global takes a prefix.** A global that a function
  changes is named `h:n!` (h for hidden or helper: private to the
  file) everywhere: where the top level first binds it, and in every
  function that changes it. A library's exported variable, `l:n!`, is
  changed the same way.
- **The function's own prefix does not matter.** A `u:` function and an
  `h:` function follow the same rule. What matters is how the global is
  named.

## Side by side

`plain.xtl`, the wrong way: the global is a plain `n!`.

```
n! := 0
u:s_et := { x -> n! := x }
_ := p_rint! u:s_et 5
n!
```

It prints `5` (the function's local) and then `0`: the global never
changed.

`hidden.xtl`, the right way: the global is `h:n!`, at the top and in
the function.

```
h:n! := 0
u:s_et := { x -> h:n! := x }
_ := p_rint! u:s_et 5
h:n!
```

It prints `5` and `5`: the function changed the global.

The same holds for a counter. `bump.xtl` reads the global and makes a
local from it, so the global stays `0`:

```
n! := 0
u:b_ump := { x -> n! := n! + x }
_ := p_rint! u:b_ump 5
n!
```

`bump-hidden.xtl` adds to the global on each call and prints `7`:

```
# lint: allow global-mutable
h:n! := 0
u:b_ump := { x -> h:n! := h:n! + x }
_ := u:b_ump 5
_ := u:b_ump 2
h:n!
```

## `h:n!` and `n!` are different names

`h:n!` is not a way of writing `n!`: they are two variables. A
function may change `h:n!` only when the top level binds `h:n!`.
`mixed.xtl` binds a plain `n!` at the top and changes `h:n!` in the
function:

```
n! := 0
u:s_et := { x -> h:n! := x }
u:s_et 5
```

The program is refused before it runs:

```
error[bad-binding]: h:n! is not defined at this file's top level: a prefixed variable is defined there, and a function only changes it
 --> reg/fixtures/globals/mixed.xtl:5:18
  |
5 | u:s_et := { x -> h:n! := x }
  |                  ^^^^^^^^^
```

## The lints, and when they occur

`xetal lint FILE` reports these. None of them stops a program from
running; the error above does.

| Lint | Group | When it occurs | What it means |
| ---- | ----- | -------------- | ------------- |
| `global-assigned-in-function` | correctness | A function binds the name of a plain top-level `!` variable from a value that reads it: `n! := n! + x` (`bump.xtl`). | A bug: the code reads as if it changed the global, but it makes a local and the global stays as it was. Every such binding is reported, in each function that has one. |
| `shadowed-global` | style | A parameter, or a fresh local that does not read the global, has the name of a top-level `!` variable: `n! := x` (`plain.xtl`). | The local hides the global. If the global was meant, name it `h:n!`; if not, name the local differently. |
| `global-mutable` | style | A `!` variable is bound at a file's top level, plain, `h:` or `l:`, once per variable (`plain.xtl`, `hidden.xtl`, `bump.xtl`). | A reminder, which also fires on correct code: a global that changes is the exception. Keep the state in a function, or write `# lint: allow global-mutable` above the binding where a global is the point (`bump-hidden.xtl`). |

`xetal lint --explain NAME` explains each one. A file with no top-level
`!` variable (`state.xtl`, below) gets none of them.

## The fix

`global-assigned-in-function` carries a fix: rename the global to
`h:n!` everywhere it is written. `xetal lint --fix FILE` applies it.
When several functions rebind the same global, each is reported, and
the rename is made once for all of them (`reg/lint-same-global` and
`reg/globals-fix`):

```
m! := 0
u:g_u := { x -> m! := m! + x }
h:g_h := { x -> m! := m! + 10 * x }
```

becomes

```
h:m! := 0
u:g_u := { x -> h:m! := h:m! + x }
h:g_h := { x -> h:m! := h:m! + 10 * x }
```

## Often better: no global

State that goes in as an argument and comes out as the result needs no
global, no prefix and no lint. `state.xtl` prints `7`:

```
u:b_ump := { n x -> n + x }
(0 u:b_ump 5) u:b_ump 2
```

Use an `h:` global when the state really belongs to the file, such as
a counter many functions share. Pass the state when only the caller
needs it.

## See also

- `docs/lang-choices.md` M6: the decision that functions use locals and
  change a global only through a prefixed name.
- `docs/lint.md`: every lint, its group and level.
