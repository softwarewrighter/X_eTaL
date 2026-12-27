# Typing X_eTaL

X_eTaL source is plain ASCII typed on a US keyboard. No input method,
Espanso snippet or special font is needed. What the display draws as
an underline, a subscript or a superscript is typed as a short ASCII
mark on a name, so a few keys in become one decorated glyph out:
`o_-_2` (five keys) displays as o underlined, a minus, and a
subscript 2.

`demos/keys.xtl` has every form below on a line of its own, each
with what you type in its comment: `just pp demos/keys.xtl` shows them
drawn beside their spelling, and `just show demos/keys.xtl` runs them.

Espanso or editor snippets still work if you like them, but they must
produce the ASCII spelling: decorated Unicode is not accepted as
input. `xetal render --raw` turns decorated text back into source.

## Variables and function names

A name starts with a letter and continues with letters and digits.

- A **variable** has no underline: `x`, `n`, `board2`.
- A **function name** has exactly one underline, typed as `_`
  directly after its first letter, which it underlines: `r_ev`
  (reverse), `s_quare`. An underline anywhere else is an error that
  shows the right spelling.
- A function name may end in one **mark**:
  `| - / \ + * < > ~ ! ? % $ &`. Built-ins use marks only where APL
  gives them meaning (`r_/` reduce, `s_\` scan, `o_-` rotate); by
  convention `?` ends a predicate (`e_mpty?`) and `!` a function with
  a side effect (`p_rint!`). A name ending in `<` is a macro
  (`u_se<`).
- A trailing `!` on a variable makes it mutable: `count!`.

| Type        | Means                                       | Displayed as                    |
| ----------- | ------------------------------------------- | ------------------------------- |
| `x`         | the variable x                              | x                               |
| `r_ev`      | the built-in function reverse               | rev, r underlined               |
| `r_/`       | reduce                                      | r underlined, then /            |
| `o_-_12`    | rotate along axes 1 and 2                   | o underlined, -, subscript 12   |
| `u:s_quare` | the user function square                    | superscript u, square           |
| `c:K_`      | K from the library imported as c            | superscript c, K underlined     |
| `m:pi`      | the variable pi from the library m          | superscript m, pi               |
| `x^2`       | x squared                                   | x, superscript 2                |
| `_r` `_l`   | a lambda's right and left arguments         | APL omega, APL alpha            |
| `_u`        | a parameter the lambda never uses           | a thick low line                |

Rules that follow (each is rejected with an error and a hint):

- The underline must directly follow a letter (`a1_` is an error) and
  appears once (`a_b_c` is an error).
- The name ends after its mark: `f_-1` is an error; write `f_- 1`.
- Axes come after the function name as `_` and digits, one digit per
  axis, 1 to 9, each once: `o_-_0` and `o_-_11` are errors. The
  function `r_` on axis 2 is written `r__2`.
- `x!=3` is ambiguous: write `x != 3` (not equal) or `x! = 3`.

## Namespaces

`u:` marks your own functions, `l:` a library's own names, and other
letters name imported libraries: `u:s_quare`, `c:K_`, `m:pi`. Plain
variables like `x` need no prefix. A prefix on its own (`u:`) is an
error.

## Exponents and power

A `^` touching a value, followed by a number, is an exponent: `x^2`,
`x^-1`, `x^0.5`, `(a + b)^2`. For a computed power, use the spaced
power function: `x ^ n`. `x^n` is an error with that hint.

A `^` touching a function name, followed by a whole number, is
function power: `n_eg^3 5` applies `n_eg` three times, giving -5, and
a quoted function may carry one (`'n_eg^2 e_ach 1 2`). For a computed
count, use the built-in `p_ower`: `3 'n_eg p_ower 5`. `f_^-1`, the
inverse, is reserved.

## Symbols

`+ - * / ^ = != < > <= >= & |` are functions of two arguments:
`1+2`, `x+y`, `3 - 1`. They may touch names and numbers, except
where that is ambiguous: `3-1` is an error (write `3 - 1` to subtract
or `3 -1` for the numbers 3 and -1).

## Numbers and minus

Numbers are integers or decimals: `42`, `2.5`. A negative literal is
`-` directly before a digit, at the start or after a space, a newline,
`(`, `{`, `[` or `;`:

| Type      | Means                                       |
| --------- | ------------------------------------------- |
| `-1 0 1`  | the three numbers -1, 0, 1                  |
| `3 - 1`   | 3 minus 1                                   |
| `3 -1`    | the two numbers 3 and -1                    |
| `x - -3`  | x minus negative 3                          |

## Lambdas, quotes and statements

```
u:s_quare := { _r * _r }; u:s_quare 7
```

- `:=` binds a name; `=` is always equality.
- In `{ ... }`, `_l` and `_r` are the left and right arguments; named
  parameters come before `->`: `{ ~s_elf n -> n <= 1 ? 1 }` (the `~`
  makes a parameter lazy, and a spaced `?` is a guard); `_u` is a
  parameter the lambda never uses: `{ x _u -> x }`.
- `'` passes a function as a value: `'+ r_/ v` reduces v by plus.
- A newline or `;` separates statements; `#` starts a comment that
  runs to the end of the line.
- Strings are `"..."` with the escapes `\"`, `\\`, `\n`, `\t`, on one
  line: `"c:" u_se< "Combinators"`.

## Completion

The editors complete what you are typing. In the live demo and in
`xetal edit` the list opens under the cursor once typing pauses; at
the REPL, Tab completes the word and Tab again cycles through the
other candidates. The keys are the same everywhere: Tab or Enter
writes the chosen candidate over the word, Up and Down choose, Escape
closes the list and keeps it closed for that word, and Ctrl-G closes
it. Tab before the list has opened completes at once.

Completion has three modes:

- `auto`: the list opens by itself after a pause of 300 ms; the
  exports of libraries you have not imported join it after 1000 ms.
  The default in `xetal edit` and the live demo; the REPL shows the
  candidates in a row under the line.
- `tab`: nothing opens by itself; Tab completes (and cycles at the
  REPL). The REPL's default.
- `off`: no completion; Tab moves between the editor's panes, and at
  the REPL it indents.

Ctrl-G with no list open steps the mode down to `tab` for the session
and says so. At the REPL `)complete` shows the mode and the pauses,
and `)complete auto`, `)complete tab` or `)complete off` sets it for
the session. The settings file `~/.config/xetal/config.toml` (or
under `$XDG_CONFIG_HOME`) sets them for good, for every host or for
one:

```toml
[complete]
mode = "auto"
pause_ms = 300
index_pause_ms = 1000   # 0: the libraries not imported only on Tab
[complete.repl]
mode = "tab"
```

Names come likeliest first, so the first Tab is usually right: a
candidate whose spelling starts with what you typed before one matched
by its letters alone, then the names used most (in the text, earlier
inputs at the REPL, and its history), then a definition just above the
cursor before one further away or below, then your own names before
imported exports, built-ins and system macros, then the shorter; an
export that needs an import comes last.
Fixed lists (lint levels and names, `_l` `_r` `_u`, library names)
keep their alphabetical order. What is offered:

- A built-in, by its typed prefix or its plain letters: `r_` or `ran`
  offers `r_ange` with its type, `[]S` offers `[]S_HOW`.
- A name the text defines (`u:k` offers `u:k_eep`, with its line);
  at the REPL, also a name an earlier input defined.
- An alias, from its first letters: with `"st:" u_se< "Stats"` above,
  `st` offers `st:`; in a library file, `l` and `h` offer `l:` and
  `h:`.
- A library, inside the string after `u_se<`: `"x:" u_se< "S` offers
  `Stats`, the standard macro libraries, your saved files, and the
  libraries on the search path (in the file's directory, userlibs/
  and `XETAL_PATH`).
- An imported library's exports after its alias: with `"s:" u_se<
  "Stats"` above (or in an earlier input at the REPL), `s:m` offers
  `s:m_ean` with its doc line. At the REPL a library is found as
  `u_se<` finds it: in userlibs/, on `XETAL_PATH`, or a standard one.
- An export of a library nothing imports yet, named with the alias
  its header recommends: `v_ari` offers `s:v_ariance` (Stats, "adds an
  import"). Accepting it also writes `"s:" u_se< "Stats"` after the
  other imports (or after the file's `##` header); at the REPL the
  import runs first, as an input of its own. An alias already taken
  gets a digit (`s2:`), and an alias nothing imports (`s:v`) offers
  the exports of the library that recommends it. Such a candidate never
  comes first while anything else is offered.
- A name the text uses but defines nowhere, after `u:` at the start
  of a line, before anything else: with `x := u:s_core 3` above, `u:`
  offers `u:s_core` (used on line 1), and accepting it writes
  `u:s_core := `, ready for the definition. Only names already used
  are offered; none is made up.
- `_l`, `_r` and `_u` after a lone `_` inside `{ }`.
- After `# lint:` or `# lint-file:`, the level, then the lints, the
  groups and `all`.
- When nothing above matches, the words of the text (in comments and
  strings too), the nearest first, then those of earlier inputs at
  the REPL, the latest first: in a comment, `qu` offers `quickest`
  from a line above.

## Seeing what you typed

```bash
xetal lex -e 'u:s_quare := { _r * _r }; u:s_quare 7'   # tokens with byte spans
xetal render -e 'x r_ev o_-_2 u:s_quare c:K_ x^2 _l _r @'  # decorated Unicode
xetal render --latex -e 'o_-_12 x^2'                    # LaTeX math
```

The decorated form also draws `:=` as an arrow, `;` as a diamond,
`#` as APL's lamp and `*` `/` `!=` `<=` `>=` `&` `|` as their
mathematical signs. A line's `##` doc comment starts with a lamp and
a thin vertical bar, a `###` section heading with a lamp and two heavy
bars, one sign for each `#`, and their text has a style of its own. Unicode has no superscript `q`, so `q:x` is
displayed as typed; the LaTeX output has no such gap. A decimal
exponent is raised like any other, its point drawn as a raised middle
dot: `x^0.5` shows as x with a superscript 0, a dot and a 5.

Every example on this page is checked by the test suite
(`spec/lex/`, `spec/render/`, `reg/`).
