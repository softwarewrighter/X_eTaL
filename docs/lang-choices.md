# X_eTaL -- Language Choices

Status: DECISIONS COMPLETE FOR SAGA 1, CONSISTENCY-REVIEWED. Each
entry was chosen by the user, one question at a time (Q1-Q50, sub-
questions, and review items R1-R6). Section 15 lists the optional
items deliberately left for later. The lexer, renderer, parser,
formatter, Core desugaring, a scalar evaluator (saga calculus), type
inference with type-checked evaluation (saga types-and-unit), dense
arrays with the structural built-ins and a REPL (saga arrays), and
the higher-order built-ins of B6 and the search, order and random
built-ins of B7 (saga higher-order), and rotate, reverse and axis
subscripts with their multi-axis forms (saga rotate-and-axes; the Life
one-liner runs) implement it; the rest follows the sagas in `docs/plan.md`.

This document supersedes `docs/syntax-proposal.md`.

## 1. Principles

- **P1. Code is read more often than written.** Prefer the spelling
  that reads clearly.
- **P2. A definition is written once and used many times.** Verbose
  definitions are fine; terseness matters at the point of use.
- **Letters mainly.** Names are made of letters; decoration marks
  namespace and function versus variable. Any of the ~80 keys of a US
  keyboard may be used, but code should stay recognizable. A single
  letter cannot stand for every word starting with it.
- **One key, one job.** No key has two unrelated meanings.
- **One spelling per meaning.** Redundant spellings are rejected.
- **Ambiguity is an error.** The parser never picks a reading; class
  comes from tokens, never from types.
- **ASCII in, rich display out.** Source is ASCII; the display may use
  Unicode and a subset of LaTeX, and may render a multi-character
  token as one glyph (a ligature).
- **Array language surface, functional core.** Right-to-left, no
  precedence, strands, pervasive scalar functions and axes on the
  surface; curried one-argument functions underneath.

## 2. Functions, values and application

| #  | Decision |
| -- | -------- |
| F1 | Every function takes one argument. There is no ambivalence: each function has exactly one arity, and dyadic use is currying (`X f Y` is `App(App(f, X), Y)`). Monadic meanings get their own names (negate `n_eg`, reverse `r_ev`). |
| F2 | The underline is part of a function *name*. A name with an underlined letter is a function name; a name without one is a variable. The two are separate namespaces: `o\|` (if it were legal) and `o_\|` are unrelated. |
| F3 | Juxtaposition applies: `f_ x`, `x f_ y`. |
| F4 | A quote passes a function without applying it: a function name (`'r_/`, `'+`, `'u:s_quare`), a lambda literal (`'{ x -> x * 2 }`) or a train (`'['+ r_/ / t_ally]`). Quoting a variable is an error (a variable is already a value). |
| F5 | A function held in a value is applied by an underline after a lambda argument or a closing parenthesis: `_l_ x`, `(expr)_ x`, and `(f)_ x` for a variable `f`. |
| F6 | Functions that take functions put them first, data last: `'+ r_/ A` is `reduce '+ A`; rotate takes the amount first: `1 o_- A`. Swapping order is done with a flip combinator (C, APL's commute), e.g. `u:o_ver := s_wap 'r_/` then `A u:o_ver '+`. |
| F7 | There is no separate operator class. Reduce, scan, each and table are ordinary curried functions; the function-first convention gives the APL look (`'+ r_/ A` for APL `+/A`). |
| F8 | A quoted function directly left of a function name binds to it as its operand, and the pair acts as one function: `A '* t_able B` (APL `A jot.times B`), `A '= e_ach B`, `'+ r_/ A`. This is the only reading the grammar gives; it produces the same Core as the curried dyadic reading (`App(App(reduce, plus), A)`), and it works for any function taking a function first, user functions included. |
| F9 | Quoted operands chain: in `'+ '* i_nner` the operand nearest the function binds first, so a two-operand function takes its nearest operand first and reads in APL order at the use site: `A '+ '* i_nner B` (APL `A +.times B`), `'f_ 'g_ c_ompose x`. Its definition lists parameters nearest-first (`{ g_ f_ a b -> ... }`). |

## 3. Names

| #  | Decision |
| -- | -------- |
| N1 | A name starts with a letter. A variable name is letters and digits only (`x`, `n`, `board2`). |
| N2 | A function name contains exactly one `_`, directly after its first letter, which underlines that letter (`r_ev`, `s_quare`, `o_-`). A later letter (`ab_c`, the snake-style `step_`) is the lint `underline-not-first`, a warning whose fix moves the underline to the first letter, until it becomes an error (the user, 2026-11-28, from X_eTaL-video's finding: names that differ only in where the underline is, at the last letter above all, read alike; steps 232, 233). |
| N3 | A function name may end in one punctuation character from `\| - / \ + * < > ~ ! ? % $ &` (`r_/`, `o_-`, `e_mpty?`). A trailing `<` marks a macro (MC2). |
| N4 | A mutable variable name ends in `!` (see M2). A `!` touching a variable name and followed by `=` (`x!=3`) is an error asking for a space: `x != 3` (not equal) or `x! = 3` (compare the mutable variable), like the ambiguous-minus rule (review R2). |
| N5 | Namespaces are a leading prefix: `u:` for the user's definitions, `c:` for the combinator library; no prefix means the system (built-ins). The display shows the prefix as a leading superscript. Plain variables (`x`, `n`) are in the user namespace implicitly. |
| N6 | User functions are defined and called with the same full name: `u:l_ife := { ... }`, `u:l_ife board`. |
| N7 | Libraries are brought in by the `u_se<` macro (section 14); the required left argument names the library's namespace in this file: `"k:" u_se< "Combinators"`. |

## 4. Decorations

| #  | Decision |
| -- | -------- |
| D-1 | Trailing superscript key is `^`, so `^` never appears inside a name. |
| D-2 | An exponent may follow a value token (number, variable, lambda argument) or a parenthesized expression: `x^2`, `_r^2`, `(a + b)^2`. |
| D-3 | It binds to the token it touches: `1 2 3^2` is `1 2 9`; `(1 2 3)^2` squares all three. |
| D-4 | Any number literal may be an exponent, including negative and decimal (`x^-1`, `x^0.5`). An Int base with a whole non-negative exponent gives Int; otherwise Float. A negative base with a fractional exponent is an error, as is integer overflow. LaTeX renders what Unicode cannot. An Int base of any kind (a literal, a variable, an array) with a decimal or negative literal exponent is made a Float first: `x := 4` then `x^0.5` is `2.0` and `x^-1` is `0.25`, the Core of `(f_loat x) ^ 0.5`; the spaced `x ^ y` keeps T5's `Num a => a -> a -> a` (decided with the user, 2026-11-28, from the blog's finding). |
| D-5 | For now exponents are literal numbers only (phased); `x^n` is an error with a hint to use the power function. Variable or expression exponents may be added later. |
| D-6 | Power with a computed exponent is the spaced symbol `^`: `x ^ n`, `2 ^ (k - 1)`. Touching `^` is the literal superscript; spaced `^` is the function (like `-1` versus `- 1`). |
| D-10 | The spaced power function with a computed exponent: Int `^` Int gives Int, and a negative exponent at run time is an error with the hint "use a Float base: `2.0 ^ n`"; any Float operand gives Float. Integer overflow is an error (`2 ^ 100` on Ints; use `2.0 ^ 100`). (Review R5.) |
| D-7 | A superscript on a function is function power (decided with the user after the tui saga): `f_^3 x` applies f three times (`u:l_ife^4 board`, displayed with a superscript 4), with the same literal-number rule as D-4/D-5; a computed count uses the built-in `n 'f_ p_ower x`, as spaced `^` does for numbers (D-6). `^-1` (the inverse) stays reserved. The count is a whole number, 0 or more (`f_^0` is the identity); `f_^n` with a name, `f_^1.5` and a power on a symbol (`+^2`) are `error[bad-power]`, and a power on a parenthesized function (`(r_ev)^2`) is an error; `p_ower` with a negative count is `error[domain]`. `f_^3` means `3 'f_ p_ower` waiting for its argument, so a function repeated must return what it takes (`(a -> a) -> Int -> a -> a`): a dyadic function's power is a type error. The count is drawn in the function's color. |
| D-8 | An axis subscript is `_` followed by digits after a function name: `r_/_2`, `o_-_12`. Because a function name has exactly one underline, a later `_` always starts the subscript (`r_2` is the function `r2`; the function `r` on axis 2 is `r__2`). |
| D-9 | One digit per axis, axes 1 to 9: `_12` means axes 1 and 2. A spelling for axes above 9 is reserved for later. |
| D-11 | A parenthesized expression applied as a function (F5, typed `(expr)_ x`) is drawn with both its parentheses underlined and no `_`: `(u:p_ow 3)_ 2` is drawn as `(u:p_ow 3) 2` with both parentheses carrying a combining low line (U+0332, as an underlined name's letter does), so an underline means "a function" for a name and for a parenthesized expression alike, and nested applications show where each starts and ends. The `_` itself is not drawn. The underline is as strong as the medium allows: the terminal's underline attribute (SGR 4) where colors are drawn (`--color`, the editor, the REPL's line), a CSS underline in HTML (the pages, the live demo; thicker than text decoration's default), `\underline{(}` and `\underline{)}` in LaTeX, and the combining low line only in plain text. Spaces are never underlined. Typing is unchanged, and the raw form round-trips: an underlined `)` reads back as `)_`, an underlined `(` as `(`. Decided with the user, 2026-11-07 (step 189). |
| D-12 | Rainbow delimiters: every bracket, `()`, `{}` and `[]`, is colored by its nesting depth (all kinds count together), from a cycle of four colors chosen apart from the classes' colors (built-in blue, your functions green, library functions cyan, lambda arguments magenta, numbers yellow, symbols light blue): gray, orange, pink and white in a terminal, with darker shades where the background is light. A bracket's pair has the same color; a bracket with no pair keeps the error color. An applied group's parentheses (D-11) keep their underline and take their depth's color too. Only where color is drawn: on by default in the editor, the REPL's line and the live demo (each with a switch to turn it off: `XETAL_RAINBOW=off` in a terminal, the Rendered pane's "plain brackets" box in the live demo), and on in the project's own pages (the doc site, the literate documents, the poster, which pass `--rainbow`); off by default in `xetal render --color` and `--html` (`--rainbow` turns it on), so others' published snippets change only when asked; plain text and LaTeX are not colored. Decided with the user, 2026-11-10 (step 190). |

## 5. Arrays and axes

| #  | Decision |
| -- | -------- |
| A1 | Leading-axis theory: with no subscript, every axis-taking function acts on the first axis (as in J and BQN). |
| A2 | Rotate is `o_-` (like APL's circle-minus, first-axis rotate), amount on the left; a positive amount moves items toward the front as in APL, J and BQN (`1 o_- 1 2 3` is `2 3 1`), and amounts wrap around. `o_\|` is reserved; `o_\` (transpose) and `o_/` are future candidates for the mirror family. |
| A3 | Reverse is `r_ev` (`r_ev_2` along axis 2). |
| A4 | A list of amounts with a multi-axis subscript means every combination, with one leading result axis per subscripted axis: `-1 0 1 o_-_12 B` on an n by m board has shape 3 3 n m. The same holds with one axis or none: `-1 0 1 o_- V` is three rotated copies, shape 3 n (decided with the user in the rotate-and-axes saga). |
| A5 | Index origin is 1: `r_ange 5` is `1 2 3 4 5` and index 1 is the first item, consistent with 1-based axes. Not configurable (no APL-style index-origin setting). |
| A6 | An axis subscript works on any function by one rule: `f_k X` moves axis k to the front, applies f (which works on the leading axis) and moves it back. Built-ins and user functions alike: `u:n_ormalize_2 M`, and `'+ r_/_2 M` is reduce by this rule. Multi-digit subscripts (`_12`) mean something only where a function defines them (rotate, A4); on a user function they are an error for now. Moving an axis can be an index view, not a copy. On a dyadic function `_k` moves axis k of the right (data) argument only, since control arguments sit on the left (F6, B10); `A c_at_2 B` is an error for now. After f runs, a result of the same rank has its axis 1 moved back to k, a result one rank lower (f consumed the leading axis, as reduce does) is left as it is, and any other change of rank is `error[axis]` (decided with the user in the rotate-and-axes saga). |
| A7 | Nested arrays follow APL2 / BQN: any element may itself be an array (`"ab" "cde"` is a 2-element vector of strings), with enclose / disclose built-ins. Depth is static: an enclosed item has type `Box a`, so `"ab" "cde"` is `Box Char`, `e_nclose : a -> Box a` and `d_isclose` takes it back; a nested array prints boxed, each nested item framed as APL2's DISPLAY does (decided with the user for the classics lane, replacing "no explicit box type"). v0 arrays are flat (a flat array is a nested array of scalars), and v0 rules such as "`e_ach` returns scalars" are written so nesting can be added without breaking programs; the remaining questions were settled with the user in the classics lane's nested-design step (B14). |
| A8 | Amend (X_eTaL-games' ask G3): `s a_mend (p, v)` is a new array, s with its major cells at positions p (1-origin, A5) replaced by the cells of v, in order; s is unchanged (values are immutable). v has one cell per position, or is a single cell that every position takes. A position outside s is `error[index]`, a count or cell shape that does not fit `error[shape-mismatch]`; a position given twice takes its last value, as APL's does. The axis subscript works as everywhere (A6): `M a_mend_2 (p, v)` replaces columns. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| A9 | Mix (X_eTaL-demos, X_eTaL-games' G15): `m_ix v` turns an array of boxes (what `m_ap` gives) into one array whose leading axes are v's and whose trailing axes are the items', as APL2's first-axis mix. Items of lower rank get leading axes of length 1; shorter items are padded at the end with their kind's fill (0 for numbers, a space for characters, an empty box for boxes, T9). Items of different kinds are a type error (one element type, T7). `d_isclose` still opens one box. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| A10 | Rank (X_eTaL-demos, X_eTaL-ML: grade per row): `k 'f r_ank x` applies the monadic f to each rank-k cell of x (the cells of its last k axes; a negative k counts from the front, `-1` the major cells), and assembles the results along x's other axes, mixed as `m_ix` mixes them (A9). `1 'g_rade r_ank M` grades each row of M. A dyadic form waits for an ask. It is a three-argument built-in placed as `p_ower` places its count. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| A11 | Fill is constructed, never extracted (the user, 2026-11-29). A fill element is a property of an array's element type, not an element of the array: built-ins that construct an array may manufacture fill to complete it (`t_ake` overtaking, `r_eshape` of fewer items than the shape holds, `m_ix` padding, B10, A9), while built-ins that retrieve an existing element (`f_irst`, `s_elect`) never substitute fill: retrieving from an empty array is an error (`f_irst ""` is `error[empty]`, `1 s_elect ""` is `error[index]`). Counting (`t_ally ""` is 0) and empty results (`0 t_ake "abc"` is `""`) need no fill. Fill exists only where the element type is known at run time (T9): a space for characters; numbers have none yet, since an empty number array does not record Int, Float or Bool (D219). See the examples and rationale below. |

A11 in examples (each run at bcdd3530):

| Expression | Result | Why |
| ---------- | ------ | --- |
| `f_irst "abc"` | `a` | extracts an existing element |
| `f_irst " "` | a space | extracts an existing element |
| `f_irst ""` | `error[empty]` | no element exists |
| `1 s_elect ""` | `error[index]` | no valid index exists |
| `1 t_ake ""` | one space | constructs, with fill |
| `3 t_ake ""` | three spaces | constructs, with fill |
| `0 t_ake "abc"` | `""` | constructs an empty character vector |
| `2 3 r_eshape ""` | a 2 by 3 matrix of spaces | constructs, with fill |
| `t_ally ""` | `0` | counts existing elements |

Why (A11): APL2 and Dyalog return the prototype for the first of an
empty array (a space for characters), and J's head uses a fill; Scheme
(`car` of an empty list), Rust (`first()` gives `None`) and Python
(indexing an empty string) treat it as having no element. X_eTaL keeps
APL's fill where an array is being built, which is what makes
`n p_adRight ""` work, and takes the stricter reading for retrieval: a
default value silently standing in for a missing element hides the
mistake that asked for it. With the types limited to scalars, arrays
and tuples (TU13, D213) there is no option type to say "no element", so
an error is the honest answer; predictable extraction matters most to
the data-structure and algorithm libraries built on these primitives.

## 6. Lambdas

| #  | Decision |
| -- | -------- |
| L1 | Shorthand arguments: `_r` alone makes a monadic lambda; `_l` and `_r` make a dyadic (curried) one. `_l` without `_r` is an error: use named parameters. |
| L2 | `_l` and `_r` refer to the innermost enclosing lambda. |
| L3 | An inline lambda is an ordinary function, so `X { ... } Y` is a dyadic application. |
| L4 | Named parameters, decorated like names, separated from the body by `->`: `{ f_ g_ x -> f_ g_ x }`. A function parameter (`f_`) is called directly. They desugar to nested one-argument lambdas. |
| L5 | Shorthand and named parameters may not be mixed in one lambda. |
| L7 | Names resolve lexically: the innermost enclosing lambda's parameter, then outer lambdas, then the program (variables) or the system (unqualified functions). A parameter or local variable may shadow a system name; the parameter wins and a non-fatal warning is reported ("parameter `r_ev` shadows the built-in reverse"). Warnings go to stderr, do not change the exit code, and a linter may treat them as errors. New built-ins therefore never break existing programs. (Review R6.) |
| L6 | A niladic function is defined with `@` as its only parameter: `u:n_ow! := { @ -> ... }`, and called as `u:n_ow! @` (the `!` marks the effect, by the style guide). There is no `_@` call sugar; the subscript slot is for axes only. Extended (decided with the user, 2026-10-04): `@` may also stand among named parameters for an argument that takes only Unit, as a macro side that takes nothing does (`m:l_ine< := { @ @ -> ... }`, `{ @ path -> ... }`); `{ @ r -> b }` lowers as `{ @ -> { r -> b } }`, and `~@` is an error. |
| L8 | An unused parameter is spelled `_u` (decided with the user and the blog's agent, 2026-10-20; supersedes D140's "no opt-out spelling"): `{ _u -> 42 }`, `{ x _u -> x + 1 }`, `{ a ~_u -> a }` (lazy, so never evaluated). It stands only in a parameter list, may repeat, and is never read: `_u` in a body is `bad-lambda-arg` ("name it to use it"), and it cannot make a shorthand lambda (`{ _u + 1 }` is an error; L1 counts `_l` and `_r` only). `_` keeps its one meaning (discard a value, skip a pattern's part; TU4). The `unused-binding` lint never reports it, so no `# lint: allow` is needed; the type checker gives it a type nothing constrains. Drawn as a thick low line (the lower one-eighth block, U+2581) in every view, and typed back as `_u`. |

## 6a. Trains

| #  | Decision |
| -- | -------- |
| TR1 | Trains are written in square brackets. A fork `[F G H] x` is `(F x) G (H x)`; dyadically `x [F G H] y` is `(x F y) G (x H y)`. Elements are function expressions: names, symbols, or quoted-operand derived functions (`'+ r_/`). |
| TR2 | A two-element train is atop: `[F G] x` is `F (G x)` (BQN / Dyalog, not J's hook). |
| TR4 | A train's arity comes from where it is written: `[F G H] x` is monadic, `x [F G H] y` dyadic. A train bound to a name or quoted is monadic (`u:a_vg := ['+ r_/ / t_ally]`); a named dyadic train is written as a lambda, `{ a b -> (a F b) G (a H b) }`. Decided with the user during the core-desugar step. |
| TR3 | Longer trains group from the right into forks: `[A B C D E]` is `[A B [C D E]]`. Trains desugar to ordinary application; nothing train-specific reaches the evaluator. |
| TR5 | A value may stand in a fork's left slot (Dyalog, J): `[A g h] x` is `A g (h x)`, and `x [A g h] y` is `A g (x h y)`, where A is a value by its tokens (a number, a string, a value name, a parenthesized value). A value in a middle or right slot, or in an atop, stays `bad-train`. Decided with the user, 2026-11-24 (step 201; step 211; docs/combinators-macros-and-trains.md). |
| TR6 | A one-element train is APL's commute operator: `[F] x` is `x F x` (selfie, the Warbler) and `x [F] y` is `y F x` (commute, the Cardinal, as `s_wap`); F may be any train element, a derived function too (`['m_od t_able] r_ange 5`). `[]` and a bracketed value (`[3]`) stay errors. Chosen over a name (`s_elfie`, `r_eflex`: a derived function cannot be passed to one) and over `:)`, `:~` and `:s_`. Decided with the user, 2026-11-24 (step 201; step 212). |

```
u:a_vg := ['+ r_/ / t_ally]      # fork: sum divided by count
u:a_vg 1 2 3 4                   # 2.5
[n_eg a_bs] x                    # atop: negate the absolute value
```

## 6b. Conditionals

| #  | Decision |
| -- | -------- |
| G1 | Branching uses APL dfn-style guards inside lambdas: a statement `condition ? result` returns `result` from the lambda when the condition is true; otherwise evaluation continues with the next statement. Only the chosen result is evaluated, so recursion terminates. The guard is a spaced `?`; a touching `?` ends a predicate name (`e_mpty?`). |
| G2 | A guard's condition must be a scalar Bool (or Int 1 / 0, per T1); an array condition is an error. If no guard fires and no plain statement follows, it is an error. Guards exist only inside `{ }`. |

```
u:f_act := { n ->
  n <= 1 ? 1
  n * u:f_act n - 1
}
u:s_ign := { x -> x < 0 ? -1; x = 0 ? 0; 1 }
```

## 7. Statements, bindings and comments

| #  | Decision |
| -- | -------- |
| S1 | Binding is `:=` (`x := 3`); `=` is always equality. The display may render `:=` as APL's left arrow. Accepting the arrow as input is a far-future idea. |
| S2 | A newline separates statements at the top level and inside `{ }`; inside `( )` and `[ ]` it is whitespace. |
| S3 | `;` separates statements on one line (APL's diamond), at the top level and inside `{ }`; it is an error inside `( )` and `[ ]`. Empty statements are ignored. The display may render `;` as the diamond. |
| S4 | `#` starts a comment anywhere on a line and runs to the end of the line; the newline still separates statements. The display renders `#` as APL's lamp. |
| S5 | Scripts use the extension `.xtl` and start with `#!/usr/bin/env xetal` (a plain comment). `xetal FILE` runs FILE. |
| S8 | A Float literal may have an exponent: `e` or `E` right after the digits, then an optional `-` and digits, all touching, is one number token (`1.5e-7`, `6.02e23`, `2E3`), always a Float. The `-` inside an exponent is part of the number and never subtraction; a spaced `e` is a name as before (`1.5 e3` is a number and a name). Printed results stay as today. Asked for by X_eTaL-demos (ask D4); decided with the user, 2026-10-02. |
| S7 | The command is `xetal` (easy to type, matches the crate slug). `x_etal` is installed as an alias (symlink), so `#!/usr/bin/env x_etal` also works. The display name stays `X_eTaL`, which decorates as X underlined, matching the logo. |
| S9 | Comments by count of `#` (each drawn as I4 says; the Emacs Lisp convention): `#` lines and end-of-line remarks are ordinary comments, ignored by `xetal doc`; `##` is documentation (the block at the top of a file, after any `#!`, documents the file, whatever follows it, a blank line or not; any other block documents the definition directly below it; a block with nothing to document, above an import, an expression or a `###`, makes `xetal doc` warn `doc-unattached` rather than vanish); `###` is a section heading (it groups the definitions after it, an anchor and a table-of-contents entry). Inside `##`, backquoted code is drawn decorated, and an example is a transcript: `## >> expression` and the expected output on the following `##` lines (`## error[code]` for an expected error), shown by `xetal doc` and run by its doctests. Decided with the user, 2026-10-04; not yet implemented (Saga 32). |
| S10 | Doc examples are run (Saga 32 step doc-test), as rustdoc runs doc tests: `xetal doc --test FILE` runs the file's `## >>` examples and compares what each prints with the `##` lines under it. A `##` block is one session: each example runs after the earlier examples of its block, whose definitions it sees (and whose output is not shown again). Each runs as `-e` text would (`f_ile<` is `-e`, imports are found from the current directory, then `XETAL_PATH` and the standard libraries), after the program for an example in a program file, and after nothing else in a library: an example that uses a library imports it itself, as a reader would (`## >> "s:" u_se< "Stats"`, then `## >> s:m_ean 1 2 3 4`), so it can be copied and run as it stands. An expected `error[code]` line matches an error with that code; other lines match the output exactly; an unexpected error fails the example; warnings are not compared. The gate runs it over `lib/`. Decided with the user, 2026-10-04. |
| S11 | Tags in doc comments: a `##` line starting `@` is a tag on the definition its block documents. `@test` makes a definition of `@` (`u:t_estSum := { @ -> ... }`) a unit test for `xetal test`; `@expect error[code]` says the test must stop with that error, `@skip` leaves it out (counted as skipped), `@tag name` puts it in a group that can be run alone. Any other `@word` is an error, so a misspelled tag never silently skips a test. Decided with the user, 2026-10-04; not yet implemented (Saga 33). |
| S12 | Lint directives are ordinary comments: `# lint: LEVEL NAME...` (LEVEL allow, warn or deny; a NAME is a lint, a group or `all`, separated by spaces or commas) at the end of a line covers that line, and on a line of its own the top-level statement below it, all its lines; `# lint-file: LEVEL NAME...` covers the file. Only a single `#` counts (never `##` or `###`), and a misspelled level or name is itself a finding (`unknown-lint`), never silently ignored. The narrowest scope wins, then the most specific name (lint over group over `all`), then the last; the command line (`xetal lint -A/-W/-D`) is the widest scope. Read by `xetal lint` (docs/lint.md), and by `xetal run`, the REPL, the notebook and the live demo for the warnings they print, each warning by the comments of the file it is in: an allowed one is not printed; a run never fails on a lint (L7). Decided with the user, 2026-10-10. |
| S13 | `|>` joins the stages of a pipeline in a macro's text, typed `|>` and drawn as U+25B7, the white right-pointing triangle (in JuliaMono): one token, never `|` then `>` (spaced apart they stay or and greater). It is not a function: in code it is `unexpected-token`, so it appears only inside a macro's text, where a pipeline written as a code string (`@ p:p_ipe< c"X \|> it nn:d_ense W1 \|> nn:r_elu"`) is drawn with its stages decorated and its joins as triangles, as it is typed. Chosen with the user 2026-10-18 over a draw-only ligature, notation drawing (MC32) and stages without joins; `v>` was refused (`v` is a name), and the triangle over U+2A1F (Z notation's forward composition), U+00BB (a guillemet), U+2016 (a double bar) and APL's del and delta. Whether `x \|> f_` becomes a real operator (reverse application) is left for later. |
| S14 | `$` labels a pipeline stage's value in a macro's text, typed `$h` (or `$(q, k)` for a tuple) and drawn with U+25B9, the small white right-pointing triangle (in JuliaMono), a small sibling of S13's join: one token that touches the name or tuple it gives (`$ h` is `bad-label`), and, like `\|>`, `unexpected-token` in code. A label is a plain name local to the pipeline, bound once; later stages name it, which is how a pipeline fans out and in (`z \|> 'm_ax r_/ it $m \|> e_xp z - m $e \|> e / '+ r_/ e`). Chosen with the user 2026-10-18 over `:h`, `%h` and the left-pointing and filled triangles, after examples of chains, fan-out and fan-in, tuples, subpipes (a function defined by a pipeline, used as a stage) and dynamic depth (`n 'u:b_lock p_ower it` as a stage). `$` as a prefix stays apart from a possible `$` suffix on function names (section 16). System's `e_ach<` template word `$w` is unaffected: templates are not code and stay plain strings. |

## 8. Symbols

All symbol functions are dyadic. Two-character symbols are single
tokens; the display may render each as one glyph.

| Input | Meaning | Displayed as |
| ----- | ------- | ------------ |
| `+` | add | plus |
| `-` | subtract | minus sign |
| `*` | multiply | times sign |
| `/` | divide | division sign |
| `^` | power (spaced) | superscript |
| `=` | equal | equals |
| `!=` | not equal | not-equal sign |
| `<` `>` | less, greater | same |
| `<=` `>=` | less or equal, greater or equal | single glyphs |
| `&` | and | logical and |
| `\|` | or | logical or |
| `\|>` | joins pipeline stages in a macro's text (S13); not a function, an error in code | white right-pointing triangle |
| `$` | labels a pipeline stage, touching its name (S14); not a function, an error in code | small white right-pointing triangle |

Named instead of symbols: `n_eg` (negate), `n_ot` (not), `m_od`
(remainder, maths order: `7 m_od 3`), `d_iv`, `m_ax`, `m_in` (B7).

## 9. Types and values

| #  | Decision |
| -- | -------- |
| T1 | A real `Bool` type; `=` and the comparisons return Bool. Bool converts to Int implicitly in arithmetic (true 1, false 0). Int converts to Bool where a Bool is required: 1 is true, 0 is false, anything else is an error (at run time when only known then). |
| T2 | `/` is true division and always returns a Float (`7 / 2` is `3.5`, `6 / 2` is `3.0`); integer quotient and remainder are the named functions `d_iv` and `m_od`. Division by zero is an error (`error[division-by-zero]` with the span), including `d_iv` and `m_od` by 0 and element-wise inside arrays. There is no `inf` / `nan` result from division. |
| T3 | `=` is exact (IEEE) equality and transitive; `(0.1 + 0.2) = 0.3` is 0. Tolerant equality is the named function `e_q~` with a fixed relative tolerance (about 1e-14): `(0.1 + 0.2) e_q~ 0.3` is 1. There is no comparison-tolerance setting. Int versus Float comparison is exact numeric comparison (`3 = 3.0` is 1); `<` `<=` `>` `>=` are exact too (tolerant versions may be added later with the `~` suffix). |
| T5 | Numeric typing is Haskell-style: arithmetic is `Num a => a -> a -> a` (Num = Int, Float); number literals are polymorphic (`3 + 2.5` and `2 ^ 0.5` type-check); comparisons return a `Truthy` type (Bool, Int) that defaults to Bool but is Int when used in arithmetic, so `(S = 3) + c * (S = 4)` is Int (T1); conditions and `& \| n_ot` take `Truthy`. An Int variable mixed with a Float needs `f_loat` (B8). A top-level binding that is not a function has its numbers defaulted when it is defined (Int), so `n := 3; n + 2.5` is a type error; a top-level condition stays a condition, so `a := 1 2 > 0` is an Int in arithmetic (`1 * a`, `f_loat a`) and a Bool in a guard, as written inline (T1; shown as Bool; fixed 2026-10-03 for X_eTaL-demos). Decided with the user in the types saga. |
| T6 | Programs are type-checked before they run: `xetal eval` and `xetal run` refuse an ill-typed program with a spanned error, and `--untyped` skips the checker for experiments. Y in its textbook shape (E3) has no finite type (`infinite-type`), so it runs with `--untyped`. Checking follows Haskell: mutually recursive `u:` definitions are generalized together once no forward reference is pending (a use before that is monomorphic); an integer literal whose type resolves to Float is a Float value (`c ? 42; 1 / 0` gives `42.0`), also inside a polymorphic function used at Float (`u:k_ := { @ -> 1 }` used as a Float gives `1.0`). Decided with the user in the types saga. |
| T7 | Array types are rank-erased, as in APL: every value is an array and a type names only the element type. `1 2 3` and `7` are both Int, `"abc"` is Char, so a scalar function such as `+ : Num a => a -> a -> a` applies to arrays with no extra rule: `1 2 3 + 1` is `2 3 4` and `u:s_quare 1 2 3` is `1 4 9`. A scalar extends to every item of an array; two arrays combined item by item must have the same shape, checked at run time (`1 2 + 1 2 3` is `error[shape-mismatch]`). A condition must be a single value (`error[not-a-scalar]`). Decided with the user in the arrays saga. |
| T8 | Comparisons: `=` and `!=` work on two values of any one scalar type (numbers compare exactly across Int and Float, T3; Char with Char; Bool with Bool), typed with a class `Eq`; `<` `>` `<=` `>=` work on numbers and on Char in ASCII order, class `Ord`; `e_q~` stays numbers only. They apply item by item: `"abc" = "abd"` is `1 1 0`. Mixing kinds (`"a" = 1`) is a type error. A class implied by another is not printed: `Num a` implies `Eq a` and `Ord a`. `m_atch` uses the wider class `Match`, which also admits tuples (TU7). Decided with the user in the arrays saga. |
| T9 | An array remembers the kind of its items (character, number, box) even when it is empty, as APL2's prototype does: `""` is an empty character vector and `0 r_eshape 1` an empty number vector, and the display marks each by its kind (`d_isplay ""` has the plain bottom line, not `~`). Every primitive that can make an empty array keeps the kind of its argument. Decided with the user, 2026-10-02 (asked for by X_eTaL-libraries, ask X5); implemented (Saga 20 steps 1 and 2): the array carries its kind, `""` sets it, and reshape, take, drop, select, replicate, catenate, ravel, first, partition's pieces, reverse and rotate, `e_ach` and `t_able` keep their argument's kind (catenate: the side that has items); step 3 shows it in boxed output and the live demo. |
| T10 | A comparison's open result type is settled at a top-level definition (X_eTaL-libraries' ask X17): when a top-level definition is generalized and a type variable of its result is constrained only by `Num` and `Truthy` (T1, T5), it defaults to Int, as Haskell defaults a numeric type, so Bits' `a_nd` is `Int -> Int -> Int`, not `(Num a, Truthy a) => Int -> Int -> a`. Inside a definition nothing changes (a comparison is still a Bool in a guard and an Int in arithmetic). A breaking change only for a caller that used such a result as a Float. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| T11 | A `Never` type, as Rust's `!` (the user, 2026-11-17): the type of an expression that never gives a value: `[]P_ANIC`, `[]S_IGNAL`, `p_anic<`, a failing `a_ssert<`'s branch, and a function every path of which ends in one of them (or calls itself without a way out) is inferred to return `Never`. A `Never` fits wherever any type is wanted, so `c ? 42; []P_ANIC "no"` is an Int, and a function such as `u:f_ail := { m -> []P_ANIC m }` is shown as `Char -> Never` rather than `Any a => Char -> a`. How it is inferred (confirmed with the user, 2026-11-19): a type variable that only diverging expressions constrain carries the class `Never`, lost when it meets any other type or variable, and printed `Never` when it is still alone; a top-level function's result variable that is in no argument and has no class at all (a result of any type the caller likes) is `Never` too, as parametricity says such a function cannot return. A value's own type keeps `Never` where it has one. Users write no `Never` until `::` signatures arrive (T4). |
| T4 | Type annotations: none in v0 (types are inferred). `::` is reserved for later signature lines (`u:s_quare :: Int -> Int`), which will be checked against inference so they cannot drift, and shown by hover and doc tools. Until then, a comment `# :: Int -> Int` above a definition is an unchecked documentation convention. `::` is admitted in one place so far: signature lines in System.xtlm declaring built-in system macros (MC21, 2026-10-04); anywhere else it is still refused. |
| M1 | Values are immutable. A name without `!` is bound once in its scope: binding it again in the same scope (a file's top level, a lambda's body with its parameters, a session) is an error, `rebind` ("a is already bound (line 1): write a! for a variable that changes"; in a session it also names `[]E_X "a"`, M4). A lambda's parameter or local named like an outer binding shadows it, as before; a lambda keeps the value it captured. A top-level function name is defined once per file (MC8 row 12). There is no indexed assignment; updates return new arrays. Changed with the user, 2026-10-08 (was: rebinding shadows in the same scope; a survey found 235 bindings across this repository and its siblings that the rule breaks, 106 of them throwaway names, M3); implemented (step 091). |
| M2 | Mutation is an explicit escape hatch: only variables named with a trailing `!` may be reassigned in place (`count! := count! + 1`), so every read and write shows it. |
| M3 | Discard: `_ := expr` evaluates `expr` for its effect and binds nothing, so it prints nothing at the top level and may repeat (`_ := p_rint! "hi"`); `_` is never a name to read. It replaces throwaway names (`said :=`, `ok :=`, `shown :=`) that M1 would otherwise forbid repeating. Decided with the user, 2026-10-08; implemented (step 091). |
| M4 | In an interactive session (the REPL, the browser REPL, notebook and org-babel sessions), `[]E_X "a"` unbinds `a` so it may be bound again: a statement of its own with a literal name, decided when the program is checked (not a run-time function); anywhere else (a file run, imported or checked; inside an expression) it is an error, so a program cannot use it to get around M1. Decided with the user, 2026-10-08 (APL's quad EX; chosen over a macro); implemented (step 091): a read of an unbound name is `error[erased]` until it is bound again. |
| M5 | A `!` variable keeps the type its first binding gives it: `a! := 42` then `a! := 3.2` is a type error (`expected Int, found Float`); to hold a Float it starts as one (`a! := 42.0`). A number's type is settled when its value must exist: a top-level statement runs when its line is reached, so its numbers are settled at that line (T5); a function's body runs at each call, so the numbers in it stay open until its uses decide (T6), and `u:f_ := { x -> a! := 1; a! := a! + x; a! }` works for an Int or a Float `x`. Types are inferred, never required (Haskell's way): a function is checked once at its definition, with a general type such as `Num a => a -> a`, and every call is checked against it before the program runs, so no type error happens at run time; it has one body, never a copy per argument type (unlike Julia's specialization); the kinds values carry at run time only choose the arithmetic. Signatures stay optional (T4). Decided with the user, 2026-10-12. |
| M6 | Functions use locals; globals are the exception (the user, 2026-11-28). A plain name bound in a function is the function's own local, a `!` one too (`acc! := 0` in a function declares a local `acc!` even beside a global `acc!`), so a function does not change meaning when a global is added above it; a function changes a global only through a prefixed name: `h:acc!` (h: for hidden or helper, private to its file, PN1) or a library's exported `l:acc!` (PN4). The grammar allows a local to hide a global; lints discourage globals: `global-mutable` on a top-level `!` variable (allowed by a `# lint: allow` where a global is the point) and `shadowed-global` on a local hiding one. `global-assigned-in-function` finds a function that makes a local from a global of the same name (`n! := n! + x`, written when that changed the global), its fix renaming the global `h:n!`. In force since step 237 (2026-12-01, D223); before it a plain global `n!` assigned in a function changed the global. |

## 9a. Evaluation

| #  | Decision |
| -- | -------- |
| E1 | Evaluation is strict by default. A lambda parameter may be declared lazy with a `~` prefix in the parameter list (`{ ~s_elf n -> ... }`): its argument is not evaluated at the call but on first use in the body, then remembered (call-by-need); unused, it is never evaluated. The body uses the parameter normally (`s_elf`, not `~s_elf`). |
| E2 | A function is evaluated before its argument, so the evaluator knows whether the parameter is lazy. Laziness is carried by the function value at run time and is not part of the static type. |
| E4 | Evaluation order is the function first, then its arguments right to left (APL order): in `x f y`, `f`, then `y`, then `x`. `(p_rint! 1) + p_rint! 2` prints 2 then 1; in a fork `(F x) G (H x)`, H's result is computed before F's. Lazy (`~`) arguments are not evaluated in this sequence, only on first use. The trace explainer steps in the same order. (Review R4.) |
| E3 | The Y combinator works in its textbook shape when its functional marks its self parameter lazy; Z also works. Y runs with `--untyped` (T6). Lazy parameters also let users write their own control structures (`u:w_hen := { c ~a ~b -> c ? a; b }`). |

Implementation note (no language change): because values are
immutable, arrays may be kept virtual. `r_ange n` and `o_ffsets n` can
be arithmetic progressions; rotate, reverse, take, drop and transpose
can be index transformations over the original (Abrams' "beating");
chains of element-wise operations can be fused (Abrams' "drag-along");
reductions can stream over virtual arrays, so `'+ r_/ r_ange 1000000000`
never builds the array. Results are exactly those of full evaluation.
Arrays have finite shape; infinite sequences would be a separate
stream type later.

## 9b. Errors of one's own

| Rule | Decision |
|------|----------|
| ER1 | A program raises an error of its own with a typed system function: `"code" []S_IGNAL "message"` stops with `error[code]: message` (type `Char -> Char -> a`), reported as any error is and, uncaught, with a non-zero exit status. `[]P_ANIC` stays (a signal whose code is `panic`). A code is spelled as xetal's own are: lowercase letters, digits and hyphens between them, else `error[bad-code]`. Decided with the user, 2026-10-04; implemented (Saga 21 step 1). |
| ER2 | Errors are caught by a typed built-in, not by a macro: it runs a protected body (a lambda of `@`) and, on an error whose code is in its list (or any error), calls a handler with an `Error` value (a built-in type: the code, the message and the place, read with quad functions). The handler's outcome is one of four: recover with a value of the body's type (unwinding to the handler), retry the body (with a limit), halt (pass the error on), or continue (ER3). A cleanup, when given, runs after the body and any handler, whatever the outcome. Retry and recover follow APL2's and Dyalog's traps and PL/I's ON-units; the outcomes as a handler's choice follow Common Lisp's restarts. Names (decided with the user, 2026-10-05): `'body []T_RAP 'handler` catches every error, the handler filtering by `[]E_CODE e` and answering `[]H_ALT e` for the rest (no code list as text the checker cannot check); the outcomes are the typed constructors `[]R_ECOVER v`, `[]R_ETRY e` (1000 runs at most, then `error[retry-limit]`) and `[]H_ALT e` (the error as it was, from where it was raised), of the built-in type `Outcome a`; `Error` is read by `[]E_CODE`, `[]E_MESSAGE` and `[]E_WHERE` (its span as errors print it; a line needs the sources, later); the cleanup is `'body []E_NSURE 'cleanup`. An error in the handler or the cleanup replaces the one being handled. Decided with the user, 2026-10-04; implemented (Saga 21 step 2), the typed continue in step 3. |
| ER3 | A typed continue: the handler's value replaces the failing expression and the program goes on from there. It is sound only where the type of that expression is known when the error is raised, so it applies to errors raised resumably. The form (decided with the user, 2026-10-05): a warning, `default []W_ARN "code" "message"`, of type `a -> Box Char -> a`, names the value to go on with where it is raised, so the type is the expression's and nothing is checked at run time; the handler answers `[]C_ONTINUE e` and the program goes on from the warning with that value. The handler runs where the warning was raised, above the stack as it stands, before any cleanup between the warning and the trap (as Common Lisp's handlers run before unwinding); `[]R_ECOVER` and `[]R_ETRY` unwind from there, running those cleanups, and `[]H_ALT` offers the warning, still resumable, to the next trap out. Uncaught, a warning is an error like a signal (the default is never taken silently). `[]C_ONTINUE` on an error raised by `[]S_IGNAL` is error[not-resumable]. Decided with the user, 2026-10-04 and 2026-10-05; implemented (Saga 21 step 3). |
| ER4 | The syntax is system macros in System.xtlm (MC18): `t_ry<`, `c_atch<`, `f_inally<`, and in a handler `r_ecover<`, `r_etry<`, `h_alt<` and `c_ontinue<`, each a wrapper over the built-ins of ER1 to ER3, so the semantics live in typed built-ins and the macros only give the syntax. The forms (Saga 21 step 4): `"body" t_ry< "handler"` is `'{ @ -> body } []T_RAP '{ e -> handler }`, the error named `e` in the handler (an anaphor, `## binds: e`, MC30); `"codes" c_atch< "outcome"` in a handler is the outcome when `[]E_CODE e` is one of the words, else `[]H_ALT e`; `"body" f_inally< "cleanup"` is `[]E_NSURE`; `@ r_ecover< "v"` is `[]R_ECOVER (v)`; `@ r_etry< @`, `@ h_alt< @` and `@ c_ontinue< @` take nothing and name `e`. Macro arguments are strings (MC17), so an outcome's value is quoted inside the handler's text. Decided with the user, 2026-10-04; implemented (Saga 21 step 4). |

## 9c. Events and tables (the Rosetta stone's host boundary)

| Rule | Decision |
|------|----------|
| RS1 | Events from the host are one typed built-in, `[]E_VENT @ : Unit -> Event`, a nominal type as `Key` is (QD6), read by `[]E_KIND e : Char` (one of `tick`, `down`, `move`, `up`, `click`, `key`, `choose`, `end`), `[]E_AT e : Float` (for a pointer event its `x y`, for a tick the seconds elapsed since the last, for a choice made in the host's controls, `choose 2 7`, which list and which item; added at step 12) and `[]E_KEY e : Key` (for a key event; a domain error for the others). A program waits on `[]E_VENT` as it waits on `[]K_EY`: the events come through the same line queue, one line per event (`tick 0.016`, `down 120 80`, `key up`), the browser posting them from the page and `xetal run --events FILE` reading them from a file, so a scripted queue is a text file and the CLI reproduces any session; at the end of input (the file's, or standard input's) the event is `end`, and a program's loop stops on it (the program decides, nothing is cut short; refined at step 5). Chosen over text lines parsed by the program (the vocabulary would be the program's, not the language's) and over one queue per kind (a loop would need a selector). Decided with the user, 2026-10-05 (Saga 34 step 1); implemented in step 5. |
| RS2 | Tabular data from a TOML file is read by two typed built-ins, strings only, data only: `"file" []L_IST "name" : Char -> Char -> Box Char` gives a top-level array of strings, and `("file" "name") []T_ABLE ("rows" "cols") : Box Char -> Box Char -> Box Char` gives the table of tables `name` as a matrix whose rows and columns follow the two named top-level lists, a missing cell the empty string. A value that is not a string, a missing list, or a file that does not parse is an error naming the file and the key; nothing in the file is ever evaluated. The axes are named in the call, not by a convention inside the file, so the file stays plain TOML any tool can read. The reader of `.xtln` (Saga 37) sits behind the same two names. Decided with the user, 2026-10-05 (Saga 34 step 1); implemented in step 6. |
| RS3 | The Rosetta data file, `demos/rosetta/data.toml`, holds the two axes as lists (`idioms`, `languages`, each a key per item) with their display names as lists in the same order (`idiom_names`, `language_names`, so `[]L_IST` reads them and they stay aligned arrays), and the matrices `input` (the binding an example runs with, per language), `source`, `output` and `notes` as tables of tables keyed idiom then language; `available` is derived in the program as `"" /= source`. (Refined at step 7 from a flat `names` table and a per-idiom `input`, neither of which the two readers of RS2 could give as an aligned array.) The first data (step 6): the idioms of docs/idioms.md's array table, the languages APL2, Dyalog, J, BQN, X_eTaL from it and K and Uiua added where confident, the rest left as missing faces for review. Decided with the user, 2026-10-05. |
| RS5 | Source text is data a program can color: `[]V_IEW "src" : Char -> Box Char` gives xetal-view's segments (the model behind the editor, the HTML export and the poster) as a matrix of boxed texts, a row per run of one class, the decorated text and the class name (the HTML export's CSS classes without their prefix). The program maps classes to colors itself (SVG spans, `v:s_pan`), and other languages' cells may carry spans of the same shape in the data (`"class text|class text"`), so one coloring model serves every language on a face and the X_eTaL column cannot drift from the language. Chosen over the host returning colored markup (the palette would live in Rust, unrestylable) and over no coloring. Decided with the user, 2026-10-05 (Saga 34 step 11). |
| RS4 | The Rosetta stone is an X_eTaL program whose host is Rust: the state machine, projection and SVG scene are X_eTaL (`demos/rosetta/`, `lib/Geometry3D.xtl`, `lib/Svg.xtl`), and the host supplies only events (RS1), tables (RS2) and the picture sink (`[]S_HOW`); `xetal run --events FILE --draw DIR demos/rosetta/rosetta.xtl` writes the frames the browser shows. The design is docs/rosetta.md. Decided with the user, 2026-10-05. |

## 9d. Tuples

Decided with the user (2026-10-07) for Saga 39 (lanes/tuples), at the
asks of X_eTaL-ML (M13: a training state of several arrays for
`p_ower`) and X_eTaL-demos (D7). `docs/tuples.md` has the reasoning and
the alternatives. The types stop there (TU13): scalars, arrays and
tuples, with no records, sums or recursive types.

| Rule | Decision |
|------|----------|
| TU1 | A tuple is written in parentheses with commas: `(w, m, v, k)`. Each part is a whole expression, read right to left on its own. A comma is legal only directly inside parentheses (and in a pattern, TU3): `1, 2` is an error, and so are `(1,)` and `(, 1)`. `(x)` stays grouping, so there is no one-part tuple; `@` stays the unit value. |
| TU2 | A tuple's type is written and printed as the literal is: `(Float, Float, Float, Int)`. Its parts are the ordinary rank-erased types (T7), so `(Float, Int)` is a pair of a Float array of any rank and an Int array of any rank; parts may be polymorphic and unify part by part (`(a, b) -> (b, a)`). A tuple is not an array: it has no shape, rank or items. |
| TU3 | A tuple is taken apart by a pattern only: in a binding at the top level or in a lambda, `(w, m, v, k) := s`, and in a lambda's parameters, `{ (w, m) -> ... }` (monadic, its argument a pair) or `{ (w, m) x -> ... }` (dyadic, its left argument a pair). Patterns nest: `((a, b), c) := t`. There is no projection by position; named access is by a pattern, or by accessor macros over the tuple (TU13). |
| TU4 | In a pattern, `_` binds nothing and may repeat: `(w, _, _, k) := s`. Outside a pattern `_` is never read: `_ := expr` discards a value (M3), and any other bare `_` is an error (`_l` and `_r` are the lambda arguments). |
| TU5 | A tuple used where an array is expected, an array where a tuple is expected, or a pattern of the wrong size is a type error, reported before the program runs with spans on both sides ("a pair where a 4-tuple is expected"). |
| TU6 | A tuple prints on one line, `(1 2 3, 4.5, 7)`, when every part prints on one line; when a part prints on several (a matrix), every part is a block of its own introduced by its position (`(1:` ... `, 2: 4.5` ... `)`). Boxed printing and DISPLAY draw a tuple as a box with a distinct corner. The layouts are pinned by goldens. |
| TU7 | `m_atch` compares two tuples part by part and answers one truth. `=` and arithmetic do not reach into tuples: `(1, 2) = (1, 2)` and `(1, 2) + 1` are type errors ("expected an array, found a tuple"). Pervasion through tuples may be added later without breaking a program. So `m_atch` has a class of its own, `Match`: what `Eq` admits, and tuples whose parts are in `Match`; its type is `(Match a, Truthy b) => a -> a -> b`, while `=` keeps `Eq` (T8). Each part compares as a whole array, shape first, then items. |
| TU8 | A tuple is not an array item in v1, but it can be boxed: `e_nclose (1, 2.5)` is a `Box (Int, Float)`, `m_ap` of a function giving a tuple boxes each result, and a vector of boxed tuples is the array of tuples. Unboxed arrays of tuples (stored as a tuple of arrays, as Futhark does) are a later decision. |
| TU9 | The higher-order built-ins are unchanged: their types are polymorphic, so `p_ower` repeats a step on a tuple state (`n 'f_ p_ower (w, m, v, 0)`), and `c_ompose`, `s_wap` and the others take tuples as they are. `e_ach` still needs one value per call; `m_ap` collects tuples (TU8). A type variable still means an array of any rank (T7): `r_ev : a -> a` does not take a tuple. A variable that may be any value, tuples included, carries the class `Any`, which is how such types print: `i_d : Any a => a -> a`, `p_ower : Any a => (a -> a) -> Int -> a -> a`, and a lambda that only passes its argument on, `{ s -> s } : Any a => a -> a`. In a built-in's signature every variable is an array unless written `Any a`; `i_d`, `l_eft`, `r_ight`, `p_rint!`, `c_ompose`, `s_wap`, `p_ower` and the error quads are. Decided with the user, 2026-10-07 (Saga 39 step 3). |
| TU10 | A tuple is a Core form of its own, and a pattern desugars to bindings of projections in Core, so the evaluator never sees surface patterns (rule 5). Each sugar has a normalization test: a lambda with a pattern parameter and the same lambda binding its argument with the pattern give identical Core (rule 8). |
| TU11 | Every name a pattern binds is a binder for macro hygiene (MC30) and for the shadowing warning (L7). The formatter round-trips tuples and patterns (rule 10). |
| TU12 | A name followed by `:` and a space inside parentheses (`(w: w0, k: 0)`) means nothing in a tuple and is an error (there are no records, TU13); a namespace prefix touches its name (`u:f_`), a field colon is followed by a space. |
| TU13 | X_eTaL's types are what inference gives today and no more: scalars (Int, Float, Bool, Char, and the built-in nominal types such as Color and Key), arrays of one element type (nested through `Box a`), and tuples. No records, structs, sum types, recursive types or user-declared types are added: a structure is arrays and tuples (a linked list or tree as parallel index vectors, a graph as CSR arrays or a matrix, a choice as a small Int code), named access is a pattern or an accessor macro over a tuple, and recursive algorithms need no recursive types. Saga 29 (algebraic data) is retired. Decided by the user, 2026-11-28, with X_eTaL-data-structures and X_eTaL-algorithms (their research2, "Keeping X_eTaL Simple"); their ask for recursive types (DS1) is declined. |

## 9e. Data files: .xtln (X_eTaL notation)

Decided with the user, 2026-12-03 (Saga 37 step 1, docs/xtln.md has the design, the use cases and the comparison).

| Rule | Decision |
|------|----------|
| XN1 | `.xtln` is a strict subset of `.xtl`: every `.xtln` file is a valid X_eTaL program, and `xetal run` gives exactly the values the `.xtln` reader gives. No syntax is added for data (no superset), so data is code, as in Lisp. |
| XN2 | No new types for data: scalars, arrays and tuples (TU13). Objects, tables and dictionaries are tuples by convention (XN7 to XN9); a Boolean is X_eTaL's Bool written `1 = 1` and `1 = 0`; 0 and 1 stay Ints. JSON's and YAML's null is an absent entry; TOML's dates and times are ISO text. |
| XN3 | Values only: the `.xtln` reader is its own parser, with no X_eTaL parser or evaluator behind it, and accepts only the forms of XN6, so a hostile file is as inert as JSON (M4). Fuzz tests check it. |
| XN4 | `#` comments and `##` doc comments as in `.xtl`; a doc comment documents the file or the entry below it and is shown by `xetal doc`, but never changes a value. A doc line that is just `## table`, `## dictionary` or `## tree` directly above an entry tells a converter how to read the entry back into JSON, TOML or YAML; the value is the same either way. |
| XN5 | One canonical writer: `read (write x)` is `x`, and `xetal run (write x)` is `x`, for every value. |
| XN6 | The subset: top-level entries `name := value` (N1 names); number literals and strands; texts and strands of texts; `1 = 1`, `1 = 0` and a strand `= 1` for Bools; `f_irst "c"` for one Char; a literal shape `r_eshape` literal items, as many as the shape holds (a shape of one item gives a one-item vector, `1 r_eshape 7`, and `1 r_eshape e_nclose v` one box); `0 r_eshape 0`, `""` and `0 r_eshape e_nclose ""` for empties; `e_nclose` values joined by `c_at` for boxes; tuples, nested and across lines. Anything else is an error naming the form and its line. |
| XN7 | An object is a tuple of two or more `("name", value)` pairs with distinct names; the names travel with the value. A one-field object is the pair itself; an empty object is an absent entry. |
| XN8 | A table is an object whose values are vectors of one length (columns, struct-of-arrays). A missing cell is its kind's fill with a Bool column `<name>Given` beside it. |
| XN9 | A dictionary is an object with exactly the fields `keys` and `values`, vectors of one length: keys that are data, not a schema. Converters write one only when told (`--dict PATH`). |
| XN10 | `"d:" d_ata< "file.xtln"` reads a file when the program is compiled and binds each entry under the alias (`d:db`) with its exact type, and each object field as a camel-case leaf (`d:dbHost`). The values enter the program as values, never as source text parsed again. |
| XN11 | `"name" f_ield< obj` is a macro: it finds the field when the program is compiled and expands to its projection, so the type is exact; an unknown name is a compile error listing the fields. |
| XN12 | At run time, `("file.xtln", "entry") []X_GET example` reads an entry whose type and field names are those of the example (only its type and names are used), and whose shape (scalar or rank) is the example's, an error naming the file, the entry and the difference otherwise; `"file.xtln" []X_PUT ("entry", value)` writes one entry in the canonical form. |
| XN13 | A `.xtln` file is data, not a program: `xetal data FILE` shows its values through the reader and runs nothing. `xetal run` (and `xetal FILE`) runs a `.xtl` file always, and any other file only when it is marked executable, as a `#!` script is; an executable `.xtln` or `.xtlm` runs with a warning. A host with no executable mark (Windows, the browser) runs only `.xtl`. The extension is a convention; the boundary is the loading API: the reader, `d_ata<` and `[]X_GET` take values, never code, and a hostile file holding code is refused by the reader (XN3). (The user, 2026-12-03, revising "refuse".) |
| XN14 | The reader has limits, each refused with the line: file size, nesting depth, item count and string length, generous by default and set by the caller; `r_eshape` never repeats items, so a small file cannot declare a large array. It refuses control characters (tab and line ends aside) and characters that change the direction text is shown in; the canonical writer writes ASCII and refuses a character it has no escape for. The Rust reader is tested on arbitrary and mutated input (no panic, limits held) and round-trips generated values (`read (write x)` is `x`). |
| XN15 | `[]X_GET`'s and `[]X_PUT`'s value type is fixed where the program is compiled and passed to them, so an empty example still says Int, Float or Bool; a use whose type is not fixed there (in a function that takes any type) is a compile error, never a run-time guess, and a condition (`1 = 1`) reads a Bool. Run untyped, the example's value gives the type and an empty array in it is refused. `[]X_TEXT ("file.xtln", "entry")` gives any entry as its `.xtln` text, for a program with no type to give. (The user, 2026-12-03: "go with 1 + 2", over a Char or numeric default, which would give a value of another type than the checker proved.) |

## 10. Input and display

| #  | Decision |
| -- | -------- |
| I1 | Source is ASCII, except inside string literals and comments, which may hold any Unicode (revised with the user, so a library can greet with the drawn logo, `"hello X_ e:T a:L"` drawn with its spaces removed). Decorated Unicode input is not accepted as code: a Unicode character outside a string or comment is an error (revisit much later). |
| I2 | The display is Unicode where it can be, plus a LaTeX subset for anything Unicode lacks (for example superscript `q`, subscript `@`). A decimal exponent is raised with a middle dot (U+00B7) as its point, since Unicode has no superscript full stop: `x^0.5` shows as a superscript 0, a dot and a 5 (decided with the user; a raised fraction was set aside, since only some decimals are nice fractions). |
| I3 | The display may render a multi-character token as one glyph: `:=` as the left arrow, `->` as an arrow, `;` as the diamond, `#` as the lamp, `!=` `<=` `>=` `*` `/` `&` `\|` as their mathematical glyphs. Ligatures apply to standalone tokens only, never to punctuation inside a function name (`r_/` keeps its slash). The lambda arguments `_l` and `_r` display as APL's alpha and omega, the names of a dfn's left and right arguments (decided with the user in the tui saga; subscript l and r read poorly in terminal fonts). |
| I4 | The display draws a comment's marker by its kind (S9), one glyph for each `#` so columns are kept: a `##` doc comment line as the lamp and a light vertical (U+2502), a `###` section heading as the lamp and two heavy horizontals (U+2501) with the heading text bold, and any other comment (a `#` line, an end-of-line remark whatever its `#`s, `##x`, `####`) as a lone lamp, its other `#`s shown as typed. Doc text has a style of its own, apart from plain remarks, in every renderer: the terminal's colors (`xetal render --color`, the notebook, the editors), the web's classes (`c-doc`, `c-heading`; the live demo, the doc site, the literate pages, the poster), the diagrams, and LaTeX, which drops remarks but sets a doc line as italic text and a heading as bold. Decided with the user, 2026-10-07 (option C). |

## 10a. Printed results

Plain ASCII, as printed by `xetal eval`, the REPL and the goldens;
printed values are valid input where possible.

| Value | Printed as |
| ----- | ---------- |
| Int | `42`, `-3` (the rich display may show APL's high minus) |
| Float | shortest form that reads back exactly, always with a `.`: `2.5`, `0.1`, `5.0` |
| Bool | `1` / `0` |
| Unit | `@` |
| vector | space-separated: `1 2 3` |
| matrix | one row per line, columns right-aligned |
| rank 3 and up | matrices separated by blank lines (one more blank line per further rank) |
| empty vector | an empty line |
| string | the characters without quotes: `hello` |
| function | `<function>` (or its source text when known) |

## 11. Built-in names

| #  | Decision |
| -- | -------- |
| B1 | Built-ins are named with full words or standard short forms, first letter underlined: `r_eshape`, `r_ange`, `e_ach`, `t_able`, `t_ally`, `f_irst`, `r_ev`, `n_eg`. |
| B2 | A punctuation-suffixed name is used only where the mark carries APL meaning: `r_/` reduce, `s_\` scan, `o_-` rotate (and `o_\` transpose, later). |
| B3 | One name per built-in; no aliases (`r_ev` exists, `r_everse` does not). |
| B4 | Structural built-ins (one arity each, leading axis default, `_digits` for other axes, 1-origin): `s_hape` (shape vector), `r_eshape` (dyadic, reuses elements cyclically), `r_ange` (1..n), `t_ally` (items along the leading axis), `f_irst` (first major cell), `t_ake` / `d_rop` (first n / all but first n; negative counts from the end), `s_elect` (items at indices; "index of" would be a separate `i_ndexOf`), `r_avel` (all elements as a vector), `c_at` (join along the leading axis). |
| B5 | `o_ffsets n` gives `0 1 ... n-1`: a distinct built-in for offset arithmetic (place values, wrap-around), so 1-origin stays fixed with no index-origin setting: `10 ^ r_ev o_ffsets 3` is `100 10 1`. |
| B6 | Higher-order built-ins: `r_/` reduce and `s_\` scan (leading axis; empty reduce gives the operand's identity, or an error if it has none), `e_ach` (apply to each element; monadic or dyadic; results must be scalars until nested arrays exist), `t_able` (outer product: `1 2 3 '* t_able 1 2 3`), `i_nner` (inner product: `A '+ '* i_nner B`, pairing the last axis of A with the first axis of B as in APL and J), `c_ompose` (`'n_eg 'a_bs c_ompose x` is `n_eg a_bs x`), `s_wap` (APL commute, the C combinator: `A '/ s_wap B` is `B / A`). Reduce and scan with a multi-digit subscript work over each listed axis in turn: `'+ r_/_12 X` reduces axis 1 and then the new axis 1 (as used by Life), `s_\_12` likewise (review R1; arrives with axis subscripts). Reduce is a right fold, as in J, BQN and APL: `'- r_/ 1 2 3` is `1 - (2 - 3)`, which is 2; item k of a scan is the reduce of the first k items, so the last item of a scan is the reduce (`'- s_\ 1 2 3` is `1 -1 2`). Empty-reduce identities, shaped like one major cell and of the element type: `+ -` 0, `* /` 1 (a Float for `/`), `&` 1, `\|` 0, `=` 1, `!=` 0; any other operand (`m_ax`, `m_in`, lambdas, user functions) is `error[no-identity]`. `e_ach` is one built-in, `(a -> b) -> a -> b`; its dyadic use is currying: when f applied to an item returns a function, `A '= e_ach B` applies those item by item to B (a single value on either side extends, T7). `t_able`'s result has the shape of A followed by the shape of B. Decided with the user in the higher-order saga. A quoted function is written exactly as its name is spelled (`'u:s_quare`, `'n_eg`, `'f_`). |
| B7 | Arithmetic, search and effect built-ins: `n_eg`, `a_bs`, `f_loor`, `c_eiling`, `m_ax` / `m_in` (dyadic; `'m_ax r_/ v` is the maximum), `d_iv` and `m_od` in maths order (`7 d_iv 2` is `3`, `7 m_od 3` is `1`), `n_ot`, `e_q~` (T3), `e_xp`, `l_og` (natural), `i_ndexOf` (`5 6 7 i_ndexOf 7 9` is `3 4`; not found gives tally + 1), `m_ember?` (`2 9 m_ember? 1 2 3` is `1 0`), `m_atch` (1 when both sides have the same shape and equal items, APL's match: one result for the whole arrays, added at the user's request), `u_nique` (first-seen order), `s_ort` (ascending; descending is `r_ev s_ort v`), `g_rade` (sorting indices), `w_here` (indices of 1s), `r_oll!` (random 1..n for every item of n: `r_oll! 6 6` rolls two dice; truly random, with a seed only for tests that need one: `xetal eval --seed N` or `XETAL_SEED`; in the REPL a rolled value keeps its value), `p_rint!` (print and return the value). `s_ort` and `g_rade` are stable and ascending on `Ord` types (numbers, Char), ordering major cells lexicographically; `g_rade` gives 1-origin indices. `i_ndexOf` searches the major cells of its left argument (a matrix is searched row by row); `m_ember?` is item by item; `w_here` takes a vector (indices of a matrix would need nested arrays). Decided with the user in the higher-order saga. |
| B8 | `f_loat` converts a number to Float (T5): `f_loat 3` is `3.0`. |
| B9 | Identity and the tacks (APL's sideways T symbols) are three built-ins, because dyadic use is currying and one name cannot be both the monadic identity and the dyadic tack: `i_d x` is `x` (identity, the I combinator), `x l_eft y` is `x` (left tack, the K combinator), `x r_ight y` is `y` (right tack). In a train they fill slots by position (TR4): the hook `[i_d F G]` is `x F (G x)` (the S combinator), and the monadic fork `[F G H]` is `(F x) G (H x)` (S', Phi). Decided with the user in the arrays saga. |
| B10 | Structural details, decided with the user in the arrays saga: the count, shape or indices go on the left (`2 3 r_eshape X`, `2 t_ake X`, `2 3 s_elect X`). `s_elect` takes 1-origin indices and returns major cells; an index outside 1..n is `error[index]`. Overtake pads with a fill taken from the items, 0 for numbers and a space for characters (`5 t_ake 1 2 3` is `1 2 3 0 0`); overtaking an empty array, `f_irst` of an empty array and `r_eshape` of no items into a non-empty shape are `error[empty]`, since an empty array has no run-time fill. Amended 2026-11-29 (the user, D219): an empty text keeps its kind at run time (T9), so overtaking it and `r_eshape` of it pad with spaces (`3 t_ake ""` is three spaces); an empty array of numbers stays `error[empty]`, since its kind does not record Int, Float or Bool, and `f_irst` of an empty array stays `error[empty]`. The rule behind both: fill is constructed, never extracted (A11). `c_at` joins along the leading axis: a scalar extends to one major cell, an argument one rank lower is a single major cell (a matrix `c_at` a vector appends a row), otherwise the cell shapes must match. A scalar acts as a 1-item vector for `t_ake`, `d_rop`, `s_elect`, `t_ally` and `f_irst`; `s_hape` of a scalar is the empty vector. |
| B11 | `r_eplicate` is APL's replicate (`/` with counts): counts on the left (B10), one per major cell of the right argument, a scalar count extends to every cell, a count of 0 drops the cell: `1 0 2 r_eplicate "abc"` is `"acc"`, and a 0/1 mask compresses. A negative count is `error[domain]` (no APL fill items). Decided with the user for the classics lane. |
| B12 | `e_ncode` and `d_ecode` are APL's encode and decode (the up and down tacks), radix on the left: `2 2 2 e_ncode 5` is `1 0 1` and `2 d_ecode 1 0 1` is `5`; a scalar radix extends in `d_ecode` (`10 d_ecode 1 2 3` is `123`), and `e_ncode` of a vector gives one column per item, shape radix-length by items, as in APL. Decided with the user for the classics lane. |
| B13 | Trigonometry, decided with the user for turtle graphics: `s_in`, `c_os` and `a_tan` in radians, each `Num a => a -> Float`, and `p_i @`, niladic. |
| B14 | Nested arrays, the remaining questions (A7), decided with the user for the classics lane. Strands: a strand of string literals is a nested vector, as a strand of number literals is a flat one: `"ab" "cde"` is a 2-item `Box Char`; names and expressions side by side still do not form a strand (they are joined with `c_at` and `e_nclose`). Each: `e_ach` stays scalar-only, so programs that use it are unchanged; a new built-in `m_ap : (a -> b) -> a -> Box b` applies a function to each item and boxes every result, so a function returning arrays is mapped with `m_ap`. Partition: `p_artition` is APL2's partition, Int keys on the left, one per item: a new piece starts where the key increases, and a 0 key drops the item, so `(s != " ") p_artition s` is the words of `s`; the result is a `Box` vector. Types: `Box a` unifies only with `Box a`, never boxing or unboxing a value implicitly, so depth is part of the type; it prints as `Box Char`, `Box (Box Int)`. |
| B15 | `c_at_k` is APL's catenate along axis k (decided with the user, from the swimming-ducks demo): `c_at` defines its own axis rule, moving axis k of both arguments to the front, joining, and moving it back (A6 moves only the right argument, which would join mismatched arrays). The axes other than k must match; a scalar extends to one cell along k, and an argument one rank lower is one cell, so `M c_at_2 v` appends a column. `c_at_1` is `c_at`; several axes (`c_at_12`) are `error[axis]`. Laminate (a new axis) is not part of this. |
| B16 | Nested arrays print as APL2's DISPLAY draws them (decided with the user for the classics lane): every array in a frame, an arrow along the top (a crossed circle for an empty last axis), a down arrow on the left for each leading axis, and a mark at the bottom for what it holds (`~` numbers, a plain line for characters, a membership sign, epsilon, for boxes); a box of a simple scalar is a frame without arrows; the items of a nested array sit side by side, a space apart, centered in their row. A flat array prints as before. `e_nclose : a -> Box a` makes a box (of anything, so `e_nclose 5` is a `Box Int`) and `d_isclose : Box a -> a` opens one box; opening an array of boxes into one array (APL2's disclose of a vector) is `error[rank]` until decided. Boxes compare by what they hold in `=`, `m_atch` and the search built-ins (`Box a` is in `Eq` when `a` is) but are not ordered (not `Ord`), so `s_ort` of boxes is a type error. `xetal --ascii` draws the same pictures in plain ASCII, as APL2 did on terminals without box characters (`.` and `'` corners, `-` and `|` sides, `>` and `v` arrows, `e` for boxes), one character for one, so a picture keeps its shape; the generated reference uses it (approved by the user). |
| B17 | Transpose, decided with the user for the transpose lane (asked for by X_eTaL-demos, ADVANCEDEX and the classics): `o_\ A` (reserved in A2, B2) reverses the order of all axes, as in APL and J, so a 2 3 4 array becomes 4 3 2 and a vector or a scalar is unchanged; it is monadic, since a name has one arity (B9). `p t_ranspose A` permutes the axes: p is a permutation of 1 .. the rank of A, and axis i of A becomes axis p[i] of the result (APL's dyadic transpose without diagonals); a repeated or out-of-range axis is `error[domain]`, a p of another length `error[length]`. `o_\_jk A` swaps axes j and k (transpose's own axis rule); one digit or three are `error[axis]`. `[]P_ATH` keeps taking 2 rows, x over y. |
| B18 | `d_ecode` takes any numbers, as APL's decode does: `Num a => a -> a -> a`, Horner's rule with the radix on the left, so `x d_ecode r_ev c` evaluates the polynomial with coefficients c (lowest first) at x, and `2.0 d_ecode 3.0 -2.0 1.0` is `9.0`. Radix and digits share one number type (an Int variable and a Float do not mix, T5; number literals take either, so `2.0 d_ecode 3 -2 1` is `9.0`), so Int programs are unchanged (`10 d_ecode 1 2 3` is `123`). `e_ncode` stays Int-only: a fractional or negative radix and floating residues are left undecided. Decided with the user, 2026-10-03 (asked for by X_eTaL-libraries, ask X9, for Polynomials). |
| B19 | `r_equireShape` is a shape check: `2 3 r_equireShape X` gives X unchanged when its shape is 2 3, and is `error[shape-mismatch]` naming both shapes otherwise (`shape 3, expected 2 2`); the extents are an Int vector on the left, so a macro writes `N c_at 3 r_equireShape X`. Macros emit it after a step whose shape they promise (the pipeline's ` [N O Ho Wo]`, Equations' rank guards), and the shape lint reads it as a fact (D166). Proposed to the user, 2026-10-17 (name and form pending the user's choice). |
| B20 | What is a built-in, for mathematics (decided with the user, 2026-10-25, from X_eTaL-ML's ask M19 and X_eTaL-libraries' X22): a function is a built-in when libm gives it at full accuracy and a library cannot write it as well; everything derivable in closed form from the built-ins is a library, and an approximation of a function without a closed form is a library until the built-in exists. So `t_anh` (tanh from `e_xp` cancels near 0 and overflows past 710), `s_qrt` (the correctly rounded root; `^ 0.5` is not), `e_xpm1` and `l_og1p` (accuracy near 0), `e_rf` and `e_rfc` (the Gauss error function and its complement, no closed form) are built-ins, each `Num a => a -> Float` and item by item like `e_xp` (B7, B13); `s_qrt` of a negative number and `l_og1p` of -1 or less are `error[domain]`, as `l_og` of 0 is. `t_an`, `a_sin`, `a_cos`, `a_tan2`, `s_inh`, `c_osh`, `l_og2`, degrees, `g_amma` stay libraries. Nothing leaves the language. |
| B21 | N-wise reduction (X_eTaL-ML's ask M20, APL2's `N f/ V`): `n 'f n_wise v` reduces f over every window of n consecutive major cells of v, as `r_/` reduces (right to left), giving `1 + (t_ally v) - n` results; `2 '- n_wise v` is the differences, `2 'c_at n_wise s` the pairs. A negative n reverses each window first (`-2 '- n_wise v` is each item minus the one before); n of 0 gives one more result than items, each the reduction's identity where f has one, else `error[no-identity]` as for reducing an empty array; n beyond `1 + t_ally v` is `error[length]`. A three-argument built-in placed as `p_ower` places its count. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| B22 | Without (APL2's dyadic tilde): `x w_ithout y` is the major cells of x that are not members of y, in x's order, duplicates kept: `1 2 3 2 4 w_ithout 2 4` is `1 3`. `Eq a => a -> a -> a`, through the hashed membership of `m_ember`. Decided with the user, 2026-11-24 (apl2-decisions, step 201; step 204). Implemented 2026-11-29 (D218): y is read as `i_ndexOf` reads its right argument, so a matrix x loses the rows found among y's rows. |
| B23 | Enlist (APL2's monadic epsilon; X_eTaL-games' raze, G15): `e_nlist v` is the items of every box of v, raveled and joined into one vector, `Any a => Box a -> a`; one level of boxing is removed, as depth is static (A7), so a box of boxes enlists in two calls. An empty v gives an empty vector of the boxes' kind (T9). Decided with the user, 2026-11-24 (step 201; step 205). Implemented 2026-11-29 (D218): with no boxes at all the result is an empty number vector, as `m_ix` gives, since an empty array of boxes does not record its boxes' kind. |
| B24 | Find (APL2's find): `p f_ind x` is an Int array shaped like x, 1 where an occurrence of p begins (p of x's rank or a single item; overlapping occurrences all marked): `"ab" f_ind "cabab"` is `0 1 0 1 0`. `Eq a => a -> a -> Int`. Decided with the user, 2026-11-24 (step 201; step 206). |
| B25 | Grade down: `g_radeDown x` is the indices that order x's major cells from largest to smallest, stable (equal cells keep their order, as `g_rade` does), `Ord a => a -> Int`. Decided with the user, 2026-11-24 (step 201; step 207). |
| B26 | Deal (APL2's dyadic `?`): `n d_eal! m` is n distinct Ints drawn from `r_ange m` in random order, an effect like `r_oll!` (the same seed); `n > m` or a negative argument is `error[domain]`. `Int -> Int -> Int`. Decided with the user, 2026-11-24 (step 201; step 208). |
| B27 | Pick (APL2's dyadic disclose): `i p_ick v` is the item of v at index i (one Int per axis of v), disclosed, `Any a => Int -> Box a -> a`. A path into deeper nesting is picks in a row, `j p_ick i p_ick v`, since depth is static (A7); an index out of range is `error[index]`. Decided with the user, 2026-11-24 (step 201; step 209). |
| B28 | Depth (APL2's monadic match): `d_epth v` is v's depth, 0 for a simple scalar, 1 for a simple array, one more for each level of boxes, `Any a => a -> Int`; with static depth it is known from the type, and the built-in states it as a value. Decided with the user, 2026-11-24 (step 201; step 210). |
| B29 | APL2 left out (decided with the user, 2026-11-24, step 201): factorial and binomial are library functions (Stats), not built-ins (B20); not added on purpose: execute and run-time definition (static types), comparison tolerance (T3), index origin (A5), print precision (a global mode), shared variables (`[]S_VO`, Saga 23), user-defined operators (higher-order functions cover them), nand and nor. Domino and dyadic format were decided in step 213 (B31, B32). |
| B30 | Rank: `r_ankOf v` is the number of v's axes, 0 for a scalar (`t_ally s_hape v`, APL's rho-rho, BQN's monadic `=`), `Any a => a -> Int`, a built-in beside `d_epth` (B28) because rank is the first question asked of an array. Spelled with `Of` because `r_ank` is the rank form (A10). Asked for by the user, 2026-11-24 (step 219). |
| B31 | Domino (APL's domino), as two names, one job each: `i_nverse m` is the inverse of a square matrix, and `b s_olve a` is x with `a +.* x` equal to b, b a vector or a matrix of right-hand sides; when a has more rows than columns it is the least-squares fit (QR with column pivoting), so the best line through points (x, y) is the solve of y against a two-column matrix of ones and x. `Num a => a -> Float` and `Num a => a -> a -> Float`. A built-in by B20: a numerically sound factorization cannot be written as well in array code, and X_eTaL-ML needs it. A singular matrix, a non-square `i_nverse`, fewer rows than columns or mismatched rows is `error[domain]` or `error[length]`, never a silent result. Decided with the user, 2026-11-26 (step 213; step 223). |
| B32 | Fixed format (APL's dyadic format): `wd f_ixed v`, with wd two Ints (width, then decimals), is each number of v as text w characters wide, right-aligned, with d decimals; a negative d is scientific notation with |d| digits in the mantissa (width 10 and decimals -3 show 12345 as `1.23E4`, right-aligned, APL's form). The result is a Char array, v's shape with its last axis times w (a scalar gives one field), so columns line up. A number too wide for w fills its field with `*`, as APL does, and never widens it. `Num a => Int -> a -> Char`. A new name because `f_ormat` with two arguments would be currying (B9). Decided with the user, 2026-11-26 (step 213; step 224). |

The Life one-liner is unaffected (it uses only `r_/` and `o_-`);
words appear in the surrounding code, e.g.
`board := 5 5 r_eshape 0 0 0 0 0 0 0 1 0 0 ...`.

## 12. Sections

| #  | Decision |
| -- | -------- |
| SC1 | A symbol function applied to one argument is an error (`- 3`, `/ 2`, `2 +`): under currying it would fill the *left* argument, so `- 3` would mean "3 minus ...". Named functions still curry (`r_/ '+`, `o_- 1`), and a quoted symbol may be partially applied explicitly (`('-)_ 3`). |

What each reading of `- 3` is written as:

```
-3                        # the number negative three (negative literal)
x - -3                    # x minus negative three
n_eg 3                    # negate a value: -3
n_eg 1 2 3                # -1 -2 -3 (element by element); -1 2 3 is a literal
u:l_ess3 := { x -> x - 3 }        # "subtract 3"
u:l_ess3 := (s_wap '-)_ 3         # the same, point-free (s_wap: flip, placeholder)
u:f_romThree := { x -> 3 - x }    # "3 minus something"
u:f_romThree := ('-)_ 3           # the same, point-free: quoted minus, left filled
```

The error for `- 3` names all three fixes: write `-3` for the
number, `n_eg 3` to negate, `{ x -> x - 3 }` to subtract 3.

## 13. Strings

| #  | Decision |
| -- | -------- |
| ST1 | A string is written `"..."`. Escapes: `\"`, `\\`, `\n`, `\t`; any other escape is an error. `#` inside a string is an ordinary character. |
| ST2 | A string may not span lines (use `\n`) and may hold any Unicode (I1 as revised); a string is a vector of characters, one per Unicode scalar value, so a combining mark counts as a character of its own (`t_ally` counts code points, as APL does). A character is therefore a code point, never a byte and not always a glyph: docs/xetal-strings.md explains what that guarantees and where an operation can split a glyph. A name touching `"` is an error, reserving `r"..."` for later. |
| ST3 | A string is a 1-D array of characters: `"abc"` is a 3-element Char vector and every array function applies (`r_ev "abc"` is `"cba"`). `"a"` is a 1-element vector (no APL length-1 scalar wart). There is no scalar character literal for now. |
| ST4 | Raw strings, Rust's rules: `r"..."` holds its text verbatim (no escapes; a backslash is a backslash) and may span lines, newlines and indentation kept, ending at the first `"`; `r#"..."#`, with one or more `#`, ends only at a `"` followed by as many `#`, so it may hold `"` (`r#"X \|> "label: " c_at it"#`). A raw string is another spelling of the same Char vector as `"..."` (ST2, ST3), not a new string type: types, built-ins and the evaluator are unchanged, and it may stand anywhere a string literal may (an expression, a macro argument). Its text may hold any Unicode (I1); the code a macro parses from it stays ASCII by convention, drawn decorated by the renderers. The formatter keeps the form written, so `parse(fmt(parse(src))) == parse(src)` holds. Motivated by multi-line macro arguments (candidate L4): a pipeline written one stage per line (docs/spatial.md). A macro receives a raw argument's text as written, newlines included, so a macro that counts a newline as `;` (`i_f<`, MC14) sees a leading newline as an empty first part: start such an argument on the `r"` line. Decided with the user, 2026-10-15; implemented (Saga 41 step 1c, D156). |
| ST5 | Code strings: `c"..."` is a string whose inside is X_eTaL, declared by the writer as a token. It may span lines (newlines inside it are literal) and keeps the escapes of ST1, so a string literal inside the code is written `\"...\"`; `c#"..."#`, with one or more `#`, is the same verbatim (ST4's rule: it ends at `"` followed by as many `#`), so inner strings need no escapes: `c#"it c_at "label: ""#`. `r"..."` stays the verbatim text form for what is not code. The value is the same Char vector as the plain string of that text (no new type; a macro receives it unchanged). The rendered view keeps the prefix and the quotes and draws the inside, escapes resolved, with the rules of the code around it, one level deep: a code string inside the inside is drawn as a string (no nested code strings); a plain string stays as typed, so an equation (a notation, not X_eTaL) is written plain and a pipeline stage (X_eTaL) as code. The tools may lex, parse, format, lint and partially type-check the inside of a code string before any macro runs (docs/code-strings.md). Decided with the user 2026-10-17 (the blog agent's ask M17 in X_eTaL-ML; `cr"..."` proposed and dropped); steps 111 and 112. Its inside lexes and parses (as a lambda's body) wherever it stands, a value too, so `x := c"1 + (2"` is an error inside the string; a pipeline's text (`|>`, `$` labels) is lexed and left to its macro (the user, 2026-11-28, from X_eTaL-video's finding; step 227). |
| ST6 | Text has one model in the language: an array of characters, each a Unicode scalar value (ST2). There is no byte type and no encoded string type; encodings exist only where text enters or leaves a program (files, the network, extensions), which decode to characters and encode from them. Binary data follows the precedent of X_eTaL-extensions' audio, image and digest: a Rust decoder opens the file as binary and hands X_eTaL meaningful arrays (samples, pixels, characters, a digest), never bytes. Decided with the user, 2026-11-29 (D221; docs/xetal-strings.md). |
| ST7 | Text files are UTF-8 by default, read and written. Reading and writing may name an encoding: UTF-8 and Latin-1 first (Latin-1 decodes each byte to the code point of the same number), UTF-16 when needed; writing a character the encoding cannot hold is an error, never a substitution. Reading strips a UTF-8 byte-order mark; line endings are kept as they are (`\r\n` stays two characters), with a newline option to add only if a need appears. Encodings beyond these, and heavy ones, belong to a text extension, as audio and image formats do. The spelling of the encoding argument (a quad name has one static type, QD7) is decided with the user when it is implemented. Decided with the user, 2026-11-29 (D221). |
| ST8 | Glyphs (the user, 2026-11-29): `g_lyphs t` splits a text into its glyphs, Unicode's extended grapheme clusters (UAX 29), what a reader sees as one character, one box per glyph (`Char -> Box Char`). Characters stay code points (ST2) and a string stays an array of them; a glyph array is an ordinary nested array (A7), so `t_ally g_lyphs t` counts what a person sees, `t_ake`, `r_ev` and `s_elect` work by glyph, and `e_nlist` (B23) joins the glyphs back: `e_nlist g_lyphs t` is `t`. A character matrix is a rank error. Segmentation follows the Unicode version of the pinned `unicode-segmentation` crate (1.13.3), so glyph counts can change when it is upgraded; code point counts never do (D222). |

Planned enhancements (after the MVP milestones):

- Rust-style raw strings `r"..."` that may span lines (decided: ST4).
- Unicode text as a library-supplied type extension, once the
  language has a way for libraries to add types.

## 13a. System names (quads)

Decided with the user after the libraries saga; implemented by the
quads saga (docs/plan.md).

| #  | Decision |
| -- | -------- |
| QD1 | `[]` written touching a name is the system namespace, APL's quad: `[]A`, `[]D_L 0.5`. It is one token and displays as the quad glyph (U+2395) before the name. An empty `[]` on its own stays an error (an empty train). Class comes from the tokens as everywhere else: a name without an underline is a value, one with an underlined letter a function. |
| QD2 | System values, read-only: `[]A` the alphabet `"ABCDEFGHIJKLMNOPQRSTUVWXYZ"`, `[]D` the digits `"0123456789"`, `[]AV` the atomic vector (every character, ASCII 0 to 127, since source is ASCII), `[]TS` the time stamp (year, month, day, hour, minute, second, millisecond; read afresh each time), `[]IO` the index origin, always 1 (there is no index-origin setting, A5). |
| QD3 | System functions live in the quad namespace and are named like any function: `[]D_L s` waits s seconds (APL's DL), `[]U_CS` gives the codes of characters (`[]U_CS "A"` is 65) and `[]U_CHAR` the characters of codes (`[]U_CHAR 65` is `"A"`; QD7), `[]R_EAD @` reads a line typed by the user as a Char vector (APL's quote-quad) and `[]V_ALUE @` reads a line and evaluates it (APL's quad input). Quad names are uppercase, as in APL, so they stand out, and take no `!` even when they have an effect: the quad already marks a system facility (APL writes the delay as quad DL); a quad function still has its first letter underlined (`[]D_L` displays as the quad glyph, D underlined, L). Ordinary built-ins stay plain lowercase words. |
| QD4 | Files, the keyboard and numbers as text (decided with the user for TTTML's saved model and its moves): `t []N_PUT path` writes text t to a file (made with its directories, or replaced) and gives how many characters; `[]N_GET path` reads a file's text; `[]R_EAD @` reads a line typed at the keyboard (without its newline). `f_ormat v` is v as the text it prints as (APL's format), and `n_umbers t` the numbers in text t, separated by spaces or newlines, as Floats (Dyalog's VFI), an error for anything that is not a number. Saving an array is `(f_ormat m) []N_PUT path` and reading it back `n_umbers []N_GET path`, reshaped. APL's shared variables (`[]S_VO`) are not used for files; that name stays reserved (section 15). |
| QD6 | A terminal for interactive programs (asked for by X_eTaL-games): screen control is named, typed system functions, not escape sequences or words in text. Settled with the user (2026-10-03), choices typed, never strings: two built-in enumerated types, `Color` (black, red, green, yellow, blue, magenta, cyan, white) and `Key` (up, down, left, right, enter, escape, backspace, tab, delete, home, end, and a printing key carrying its character), are nominal types in the checker; their values are named in the standard Terminal library (`"t:" u_se< "Terminal"`, then `t:RED`, `t:UP`), which builds them with typed constructors meant for libraries (`[]C_OLOR : Int -> Color`, `[]K_NAMED : Int -> Key`), so a misspelled name is an undefined name and a Key where a Color is expected a type error when the program is checked. The screen functions are pure, typed text builders whose results a program prints: `c []F_G t` and `c []B_G t` (`Color -> Char -> Char`, a foreground or background color), `[]B_OLD t`, `r_c []A_T t` (`Int -> Char -> Char`, text placed at row and column, 1-origin), `[]C_LS @` (the text that clears the screen), so `p_rint! t:RED []F_G []B_OLD "Game over"` composes. `[]K_EY @ : Unit -> Key` waits for one key, no Enter, and `[]K_CHAR k : Key -> Char` gives a printing key's character (empty for a named one); keys compare with `=`. `[]E_RR t` writes t as a line to standard error (red in the live demo) and gives t; `[]T_E @` gives four Ints: rows, columns, 1 when output is a terminal, 1 when it does screen control. The CLI writes the screen text as ANSI sequences; the live demo's terminal interprets the same sequences into its grid. The enum machinery is general: Color and Key stay built-in nominal types (there are no user-declared types, TU13). |
| QD5 | Graphics, decided with the user for the classics lane: programs compute what to draw as ordinary arrays, and pure system functions turn them into one self-contained SVG, returned as a Char vector: `[]G_RID m` draws a Bool, number or Char matrix as a grid of cells (a rank-3 array is frames along the leading axis, animated), `[]P_ATH xy` draws points given as 2 rows, x over y, as a polyline (rows rather than the n by 2 columns first proposed, because there is no transpose yet and a turtle's running sums give the rows directly; a rank-3 array is frames of paths; confirmed by the user after merging, with transpose planned, after which n by 2 may also be accepted). `[]S_HOW svg` is the one effect: the command line writes numbered `.svg` files, the web and a future desktop app show the picture in a Draw pane. Large grids are embedded as an image inside the SVG: more than 4096 cells a frame (64 by 64), confirmed by the user. Turtle graphics is a library written in the language (`lib/Turtle.xtl`). |
| QD7 | One static type per quad name: `[]U_CS` is `Char -> Int` (the code of each character) and `[]U_CHAR` is `Int -> Char` (the character of each code, any Unicode scalar value, 0 to 1114111 without the surrogates; other codes are an error. Amended 2026-11-29, D221: it took 0 to 127 "since source is ASCII", a reason I1 removed for strings when it let them hold any Unicode, and `[]U_CS` already gives any code point; ask X16), not one name going both ways as APL's does, whose result type would depend on its argument's. A quad name without an underline (`[]A`, `[]D`, `[]AV`, `[]IO`, `[]TS`) is a value (class from the tokens, as for any name): a niladic system value, read each time it is used. `[]TS` is local time (year, month, day, hour, minute, second, millisecond), as APL's is; a host without a clock reports an error. Decided with the user, 2026-10-04. |
| QD8 | Numbers drawn on a grid (X_eTaL-games' ask G2): `s []N_GRID m` draws a number vector or matrix as `[]G_RID` does, each cell filled from the color scale s and its number written in it (in a dark or light color, whichever reads on the fill). A scale is a value of the built-in enumerated type `Scale` (as `Color` is, QD6): `[]S_CALE 1` gray, `2` heat (dark to yellow, `[]G_RID`'s), `3` diverging (blue through white to red, centered on 0), named in a library as `Color`'s are. The scale runs from the least number to the greatest (for diverging, from minus to plus the greatest magnitude). Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| QD9 | Paths read by `[]T_ABLE` and `[]L_IST` resolve against the folder of the file that names them, as `@ i_nclude<` does (X_eTaL-games' ask G13), so a program reads its data from any working directory; an absolute path is used as written, and `-e` text resolves against the working directory. `[]N_GET` and `[]N_PUT` (files a program writes and reads back) stay relative to the working directory. A breaking change: a program that named a data file from the working directory names it from its own folder. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| QD10 | The program's arguments (X_eTaL-demos' ask D19; the user, 2026-12-03): `[]ARGS` is a read-only system value, a list of boxed texts (`Box Char`), the words given after the program's file, in order, as given (the file itself is not one of them). Every word after FILE belongs to the program, verbatim, `-x`, `--name=v` and `--` included: `xetal run prog.xtl -n 5 --verbose` gives `[]ARGS` as the boxes of `-n`, `5`, `--verbose`, and so does `xetal prog.xtl -n 5 --verbose` and a `#!/usr/bin/env xetal` script run as `./prog.xtl -n 5 --verbose`. xetal's own options (`--seed`, `--draw`, `--untyped`, ...) go before FILE; after it nothing is xetal's. Without a file (`-e`, `eval`, the REPL, the editor, the live demo) `[]ARGS` is empty, never an error, so a program reads it unconditionally. A word that is not valid UTF-8 stops the run before it starts, with an error naming its position, never silently replaced. Parsing flags is a library's work (X_eTaL-libraries), not the language's. |

## 14. Macros and libraries

| #  | Decision |
| -- | -------- |
| MC1 | A macro phase runs between the lexer and the parser. It works on the token stream (not raw text), and every token keeps its original file and span, so errors inside an inlined library point at the library's source. |
| MC2 | A macro is a function-shaped name ending in `<` ("slurp in"): `u_se<`. Macros are system-provided. No keywords are introduced. The `<` suffix on function names is reserved for macros. |
| MC3 | `u_se<` is applied like a dyadic function: `"c:" u_se< "Combinators"` inlines the library with its namespace rewritten to `c:` (Python's `as`). The alias is always required; monadic `u_se< "X"` is an error, so every namespace is visible where it is introduced. |
| MC4 | The library argument is a string: an installed library name (`"Combinators"`) or a file path (`"../lib/life.xtl"`). The alias string must be a namespace (lowercase letters followed by `:`); otherwise it is a macro-phase error. A string with a `/` or ending in `.xtl` is a path relative to the importing file; a name `Name` is `Name.xtl` looked for in the importing file's directory, then in `userlibs/` in the current directory (libraries of your own; added with the user), then in each directory of `XETAL_PATH`, then among the standard libraries built into `xetal` (the repo's `lib/`). Libraries are not executable files and programs are; `xetal run` on a library lists its exports' types. Library names are capitalized by convention. Decided with the user in the libraries saga. |
| MC5 | A library defines its own names under `l:` ("this library"); a program defines under `u:`. The macro rewrites a library's `l:` to the importer's alias. There is no namespace-declaration macro. |
| MC9 | In a library, the `l:` prefix is the export list for variables and functions alike (`l:pi := 3.14...`, `l:c_ircle := ...`); top-level names without `l:` are private to the file. Importers see exported names under their alias (`m:pi`); a private name is MC8 row 11 (not defined by the library). In a library a top-level function without a namespace is private (`h_elper := { ... }`, used as `h_elper x`; one named like a built-in shadows it with the L7 warning), and a library holds only definitions, bindings and its own imports: a top-level expression there is MC8 row 16, so importing never prints (decided with the user in the libraries saga). In a program, plain top-level variables are the user's own and are the only spelling (`u:x` is an error); `u:` remains required for user functions (N6). (Review R3.) |
| MC6 | Aliases are per file. A library's own imports are private to it. The macro phase renames every library instance to a hidden, globally unique internal namespace and rewrites each file's letters through that file's alias table, so letters in different files never collide. Error messages and the display use the letter written in the file being read. |
| MC7 | Each library (identified by its resolved path) is instantiated once and shared by every file that imports it; values are immutable, so sharing is safe. |
| MC10 | Macro libraries are `.xtlm` files. A macro library defines its exported macros under `m:` ("this macro library"), as a library defines its exports under `l:` (MC5), and each definition carries the macro mark: `m:u_nless< := { cond body -> ... }`. A macro is an ordinary XeTaL function of type `(String, String) -> String`: it takes the source text written at the call as two strings and returns source, which replaces the call and goes back through the lexer (each token keeps a span pointing at the call). The importer picks the alias as for any library (MC3), and the macro phase rewrites the file's `m:` to it, so `"x:" u_se< "Control"` then `"n = 0" x:u_nless< "p_rint! 100 / n"`. `m:` is a placeholder only inside a `.xtlm` (reserved there, as `l:` is in a library); in programs and `.xtl` libraries `m:` stays an ordinary alias (`"m:" u_se< "Maybe"`). Top-level names without `m:` in a `.xtlm` are private helpers. A macro library is compiled and run before the importing file is expanded, so a file never uses a macro it defines itself. The built-in `u_` prefix stays for system macros (`u_se<`). Expansion repeats on the result, to a depth limit (an error points at the call and the macro's definition). Asked for by X_eTaL-libraries (ask X1). Decided with the user, 2026-10-02; implemented in the macros lane (2026-10-03), how a macro runs in MC23. |
| MC11 | `"m:" u_se< "Name"` finds `Name.xtl` and `Name.xtlm` together: the search directories keep MC4's order, the first directory holding either file wins, and whichever of the two it holds load under the one alias (functions and values `m:f_`, macros `m:f_<`; the `<` keeps them apart). Files from different directories are never mixed. Neither file anywhere is MC8 row 1. An explicit path (`"../x.xtl"`, `"../x.xtlm"`) loads only that file. Decided with the user, 2026-10-02; implemented in the macros lane (2026-10-03). |
| MC12 | A macro call may stand as a top-level statement or inside an expression; its expansion parses as a block of statements or as a parenthesized expression, by where it stands. `u_se<` itself stays a top-level statement (MC8 row 13). Decided with the user, 2026-10-02; implemented in the macros lane (2026-10-03). |
| MC13 | A namespace prefix is a lowercase letter followed by lowercase letters or digits, of any length, then `:` (`c:`, `b2:`, `combinators:`); the lexer and the alias check apply the same rule. It is drawn as a superscript; when a character has no superscript form (such as `q`), the whole prefix is drawn as written (`quux:`). Revises N5's one-letter convention. Decided with the user, 2026-10-02; implemented in the macros lane (2026-10-03): the lexer and `valid_alias` read a prefix alike, an all-uppercase prefix is the macro phase's hidden namespace (written in a file, `hidden-namespace`), a digit has no superscript form in a prefix (`b2:` is drawn as written, so a raised digit is always an exponent). |
| MC14 | `"c" i_f< "a; b"` is a system macro (no import; defined in System.xtlm, MC18): the value of `a` when the condition `c` holds, else of `b`. It expands to a run-time guard, `{ @ -> (c) ? a; b } @`, so the condition is an ordinary expression evaluated when the program runs, both texts are type-checked and share one type, and only the chosen one is evaluated. Its right side is exactly two expressions separated by `;` (a newline counts as `;`), else `bad-macro-argument`. Chosen over a condition known when the program is compiled: that would need constant evaluation in the macro phase and could not test run-time values, while the guard needs nothing new and keeps the program fully typed; a compile-time choice can come later as a macro library's. Decided with the user, 2026-10-04. |
| MC15 | `"c" u_nless< "b"` is a system macro: run the statements `b` unless `c` holds. It expands to `{ @ -> (c) ? @; b; @ } @`: a run-time guard (as MC14), `b` run for its effects (one or more statements, written as in a lambda body), and the value Unit (`@`) either way, so the program stays typed whatever `b` is; at the top level the statement shows `@` as any Unit statement does. Decided with the user, 2026-10-04. |
| MC16 | `"w1 w2" e_ach< "template"` is a system macro: one copy of the template per word of its left (a word is a run of characters other than white space), `$w` in the template replaced by the word (`$w` is never valid code, so a template can build names: `"sum max" e_ach< "u:$w_s := ..."`). The copies are statements, one per line, so `e_ach<` stands as a statement of its own (inside an expression it is `misplaced-macro`); no words, or a template without `$w`, is `bad-macro-argument`. It is distinct from the function `e_ach` (the macro mark makes another token). Decided with the user, 2026-10-04. |
| MC17 | System macros are expanded in each file before its imports and names are read, again on each expansion (a macro written in an argument is expanded in turn) up to 32 levels (`macro-depth`). A call is `"left" n_ame< "right"`: a string, or `@` for none (MC22), on each side, no further strings or calls beside them (`bad-macro-call`); where it stands decides its form (MC12): a statement of its own (at the top level or in a lambda body) expands to statements, inside an expression to a parenthesized expression. Text a macro copies from an argument is reported where it was written, inside the string (runs of the macro's text found in an argument map back to it); text the macro adds is reported at the whole call. `xetal expand FILE` (and `-e`) prints the program after expansion, imports and names as written. Inside an argument of `i_f<` or `u_nless<`, `_l` and `_r` would name the macro's own niladic lambda (an error); use named parameters. Decided with the user, 2026-10-04. |
| MC18 | The system macros live in `lib/System.xtlm`, written in X_eTaL like any macro library and built into the binary (so the browser needs no file). In it they are defined under `s:` (`s:i_f< := { cond both -> ... }`), as a macro library defines under `m:` and a library under `l:`, so a search for definitions tells the three apart; `s:` is that placeholder only inside System.xtlm, and everywhere else an ordinary alias (`"s:" u_se< "Stats"` then `s:m_ean x`). A system macro is never called with `s:`: `s:i_f<` is `i_f<` under whatever `s:` names (an error when that has no such macro). Decided with the user, 2026-10-03; implemented in the macros lane. |
| MC19 | System.xtlm is loaded before every file, with no import and no alias: its `s:` macros are called unprefixed (`"c" i_f< "a; b"`). A macro library that defines one of those names is an error (`system-macro-redefined`), not shadowing; a program or library cannot define a macro at all (MC10). Decided with the user, 2026-10-03; implemented in the macros lane. |
| MC20 | What only the compiler knows comes from a few hooks, quad built-ins usable only in a macro body while a call is expanded (anywhere else `hook-outside-macro`); System.xtlm wraps them as macros, and everything else in it is plain X_eTaL. Hooks: `"code place" []R_EJECT "message"` (the call fails with that code and message, reported at the macro's name, `place` `call`, or at its `left` or `right` argument), `[]S_TATEMENT @` (whether the call stands as a statement of its own), `[]F_ILE @` and `[]L_INE @` (where the call is written; inside another macro's expansion, that macro's call), `[]I_NCLUDE path` (a file's text), `[]C_FG name` (a configuration fact) and `[]G_ENSYM name` (a fresh name, MC30). Decided with the user, 2026-10-03; the `[]R_EJECT` call shape decided 2026-10-04; `[]G_ENSYM` added 2026-10-12. |
| MC21 | `u_se<` stays built into the compiler and is not declared as an `s:` macro in System.xtlm: what it does (finding, loading and binding a library's names under an alias) is not text, and a macro can only give source text, never create bindings. System.xtlm carries a comment showing how `u_se<` would be declared were it a macro (its call shape, `"alias" u_se< "Name"`, and the two texts it would receive), as a model for users, saying plainly why it is built in. Decided with the user, 2026-10-03 (replacing the proposal to declare it with a built-in body). Completed (decided with the user, 2026-10-04): `u_se<` is documented in System.xtlm by a `##` block (what it does, its search order MC4/MC11, an example) directly above a signature line, `s:u_se< :: Char -> Char -> Unit`, which declares a built-in system macro with no definition; the type is read as the catalog's signatures are and must be well formed (`bad-signature`). |
| MC22 | A side of a call that takes no argument is written `@`: `@ i_nclude< "data.csv"`, `@ l_ine< @`, `p_rint! @ f_ormat< "x = {x}"`. Every call stays dyadic (MC3). `@` and `""` are different arguments: `@` is no argument (the macro receives Unit), `""` is an empty text. A macro declares which sides it takes by its parameters' types: a side whose parameter is Unit takes only `@` (text there is `bad-macro-argument`: "takes @ on its left, not text"), a side that takes text rejects `@`. Decided with the user, 2026-10-03; how a `.xtlm` macro writes a Unit side is proposed: today by using the parameter as Unit (`{ u r -> ({ @ -> r })_ u }`); a parameter written `@` among others (`{ @ r -> ... }`, as niladic lambdas take `@`) would need L6 extended. |
| MC24 | Which macros are system macros: a macro is a system macro (in `lib/System.xtlm` under `s:`, called unprefixed) when it needs what only the compiler knows, or nearly any program could use it (the test Rust's std uses). Every domain-specific macro is a library macro, under `m:`, called under an alias, in the libraries repository or a user's own `.xtlm`. The set stays small; adding a system macro is its own decision. The set: compiler-only `u_se<` (declared, built-in body), `i_nclude<`, `c_fg<`, `f_ile<`, `l_ine<`, `e_rror<`; general-purpose `f_ormat<` (interpolation, Rust's `format!`), `d_bg<` (Rust's `dbg!`), `a_ssert<` (Rust's `assert!`), and `i_f<`, `u_nless<`, `e_ach<`. Decided with the user, 2026-10-03; `i_f<`, `u_nless<`, `e_ach<` implemented, the rest planned in the macros lane. |
| MC25 | The compiler-only system macros, each with `@` for a side that takes nothing: `@ l_ine< @` (the call's line, a number), `@ f_ile< @` (its file, a string; `-e` for command-line text), `@ i_nclude< "path"` (a file's text as a string literal, Rust's `include_str!`: from the disk at the command line, from the store in the browser), `@ c_fg< "name"` (an Int, 1 or 0 (decided): the platform, `cli` or `web`, or a flag set with `xetal --cfg NAME`), `"code" e_rror< "message"` (a compile error at the call, Rust's `compile_error!`; a macro writes it into its text to refuse a call). Decided with the user, 2026-10-04. |
| MC26 | `@ d_bg< "expr"` (Rust's `dbg!`) is a system macro: the value of `expr`, after writing `[file:line] expr = value` to standard error (`[]E_RR`), the expression as written; it stands in any expression. It is hygienic: it writes `{ v -> <print>; v } (expr)`, so `expr` is evaluated outside the lambda and its names are its own (a `v` of the program is unaffected). Decided with the user, 2026-10-03 and 2026-10-04 (hygienic form). |
| MC27 | (Renamed `c_heck<` by MC34.) `"cond" a_ssert< "message"` (or `@` for no message) reports and goes on: when the condition does not hold it writes `assertion failed: <cond as written> (<message>) [file:line]` to standard error (`[]E_RR`); its value is `@` either way, and it never stops the program, a deliberate difference from Rust's `assert!` (`p_anic<` stops). A side whose parameter is a type variable takes text or `@` alike (the message side); a message that is the text `@` reads as none (proposed). Decided with the user, 2026-10-04; implemented in the macros lane. |
| MC34 | Checking and asserting are two macros (the user, 2026-11-17; replaces MC27's name): `"cond" c_heck< "message"` is MC27's macro renamed, unchanged: it reports `check failed: <cond as written> (<message>) [file:line]` on standard error and goes on. `"cond" a_ssert< "message"` stops, as Rust's `assert!` does: when the condition does not hold the program ends with `error[assertion]: assertion failed: <cond as written> (<message>)` at the call, through `[]P_ANIC`'s mechanism (MC29); its value is `@` when it holds. `xetal migrate` rewrites an old `a_ssert<` to `c_heck<`, so a migrated program behaves as before, and each author then picks `a_ssert<` where a failure should stop. A breaking change: an `a_ssert<` written before this stops where it used to go on. The standard macro library's labeled check, `m:c_heck<` in lib/Macros.xtlm, is renamed `m:t_est<`, since a macro library may not define a system macro's name. |
| MC35 | `@ u_nreachable< @` (Rust's `unreachable!()`; the user, 2026-11-19): a system macro for a branch that should never be reached, stopping with `error[unreachable]: entered unreachable code` (and the message, given as `@ u_nreachable< "why"`) at the call, its type `Never` (T11), so it stands in any branch. It says why a path cannot happen, where `p_anic<` says something went wrong and `t_odo<` that the code is not written yet. |
| MC28 | `@ f_ormat< "x = {x}"` (Rust's `format!`) interpolates: each `{expr}` holds any expression (it ends at the first `}`), written as the function `f_ormat` writes its value (a Bool as 0 or 1); `{{` and `}}` are braces; no width or precision. It expands to `"x = " c_at (f_ormat (x))`. An unclosed `{`, an empty `{}` or a lone `}` fails while expanding (`bad-format`); an error inside a hole is reported where it was written in the string. Decided with the user, 2026-10-04; implemented in the macros lane. |
| MC29 | `@ p_anic< "bad grid size {n}"` stops the program with `error[panic]`, the message formatted as by `f_ormat<`, at the call. It is built on one new built-in, `[]P_ANIC : Char -> a`, which fails the run with that message (as `1 / 0` does) and is usable anywhere; its result type `a` lets a call type-check wherever it stands (Rust's `!`). Saga 21 may make it catchable later. `@ t_odo< "what"` (Rust's `todo!`) is a one-line system macro on `p_anic<`, stopping with `not yet implemented: what` (decided 2026-10-04); `u_nreachable<` is not added. Decided with the user, 2026-10-04; implemented in the macros lane. |
| MC30 | Hygiene is by choice, as in Common Lisp, not automatic as in Scheme (changed with the user, 2026-10-12; was automatic renaming of a macro's binders around its call's text, decided 2026-10-04). A name a macro writes stays as written, so a macro may bind a name for its call's text on purpose (an anaphor such as `it`). A macro that wants a name of its own asks for a fresh one with the hook `[]G_ENSYM "t"` (MC20), which gives `g1:t`, `g2:t`, ..., numbered in the order calls are expanded in the file, so `xetal expand`, goldens and errors are stable; the argument is a plain name, else `bad-gensym`. A name the macro declares in the `##` doc block directly above its definition with a line `## binds: it` (one or more names) is the macro's anaphor: the call's text may read it but cannot bind it again (a lambda parameter, a local binding or a pattern name, at any depth: `shadows-anaphor`, reported at the argument). `g` and a number is reserved: a program or library writing `g1:` is `reserved-namespace`, and `"g1:"` is not an alias. Why the change: the automatic renaming had to guess, from bytes, which text a macro copied from its call (runs of three bytes of an argument it took apart), so a binder and its reference could be told apart differently and the program broke (X_eTaL-libraries ask X19); a macro now says what it means. |
| MC31 | A macro declares a contract in the `##` doc block directly above its definition, three lines the macro runner checks (the user, 2026-10-17, from the Equations case where a reader dropped `^2` and summed the wrong thing in silence): `## binds: it` (MC30, the anaphora its text may use); `## takes: text text` (or `@ text`, `text @`, `@ @`; `code` in place of `text` says the side's text is X_eTaL, ST5, step 112), the shape of call it takes, checked before it runs, a call of another shape being `bad-macro-call` naming the macro and what it takes; `## uses: copied` (the default when no line is written) or `## uses: parsed`. A copying macro writes every name and number of its arguments into its expansion (punctuation and separators are free, a name may gain a namespace, text handed on to another macro inside a string counts), else `unused-argument` at the argument, naming the text it ignored; a parsing macro reads a notation and answers for it itself, with the Parsing library of X_eTaL-libraries as the way to do so (type-check-macros approach 9). Contracts are checked, not inferred: a macro without lines copies and takes any shape; a macro whose side takes text or `@` alike (`a_ssert<`'s note) declares no `takes:` line and MC22's check by type applies. A malformed line is `bad-contract` when the library loads. Decided with the user 2026-10-17 (type-check-macros approach 10); step 110. |
| MC32 | A side of a macro call may be declared a notation: `## takes: text notation` (a side's kinds are `text`, `@`, `code` (step 112) and `notation`), with `## draws: m_acro<` naming a macro of the same library that turns that side's text into its drawing (Equations: `## draws: e:t_ex<`, giving LaTeX). Where a program is drawn, a call's notation side is drawn by that macro instead of as typed; the text and the value are unchanged, and a library with no `draws:` line draws its strings as typed. General, so any library with its own notation (equations, pipelines' `\|>`, integrals) declares one; a notation is not X_eTaL, so it is never a code string. Decided with the user, 2026-10-18 (option (c) of three: a library's contract, not a new literal and not a fixed equation kind). Settled with the user, 2026-10-19: (1) no notation string kind (`n"..."`, proposed by analogy with `c"..."` and declined as a creeping feature): the three string forms stay `"..."` (text), `r"..."` (the same text read verbatim, ST4) and `c"..."` (X_eTaL, ST5), all one `Char` vector, each telling the tools something a tool can act on (`r` how to read the characters, `c` that X_eTaL's own tools may lex, draw, lint and check them); a notation is text to every tool but its library, so the only fact worth recording is which library draws it, and that is the contract's, declared once, not repeated at every call; the drawing needs the library's `draws:` macro whichever way the string is spelled, so a call-site mark would add a lexer kind, a formatter case and a lint for no new information; graphical tools that write X_eTaL emit plain strings for equations and `c"..."` for pipeline stages with no new kind. (2) The views learn of notations from the program phase, which loads the libraries anyway: the macro runner runs the `draws:` macro for each call whose contract has one and records the drawing on the call's site, and a view takes that overlay; the renderer never resolves imports itself. (3) The drawn form: the notation strings become one math box after the macro's name and the binding, which stay as code (`Y := e:e_q< [math]`), so a reader still sees which macro ran. (4) The terminal and the TUI, having no math renderer, show the typed text styled as notation; a Unicode drawing may come later. Integrals and continuous equations change none of this: an integral is an operator word inside the same equation string, drawn by the same `e:t_ex<`. Step 154. |
| MC33 | A macro naming its own library by the importer's alias (X_eTaL-ML's ask M11, X_eTaL-libraries' X14): where a `.xtlm`'s expansion names the `.xtl` library it belongs to (MC23) by that library's own prefix, the expansion is rewritten to the alias the caller imported that library under, as MC5 rewrites `l:`; a caller that did not import the library gets it imported under a hidden alias. Decided with the user, 2026-11-17 (asks-decisions, step 146). |
| MC23 | How a macro of a macro library runs: the `.xtlm` is loaded on its own when imported (its own imports first, its `m:` names in a hidden namespace; a `.xtlm` importing its own name finds itself and is an import cycle, so it imports its `.xtl` by path), and each call appends `"left" m:n_ame< "right"` to it, type-checks the whole (the call must give text, else `macro-not-text`) and runs it; what the call prints is the macro's text (a macro should not print). Text the macro gives is code at the call: errors in it are reported at the call, errors inside the macro library at its `FILE:LINE:COLUMN`. A macro's expansion may not import a library (`macro-import`). The standard macro library `Macros` (`lib/Macros.xtlm`) is the example: `m:u_nless<`, `m:d_ef<`, `m:c_heck<`. `xetal type X.xtlm` lists its macros' types. Decided with the user, 2026-10-04. |
| PN1 | `h:` is a namespace for file-private definitions, functions and variables: `h:j_oin := { b -> ... }`, `h:limit := 8`. It is legal at the top level of an app and of a library. An `h:` name is visible in its own file only: it is never exported, an importer cannot name it, and two files' `h:` names never meet. `h:` joins `u:` and `l:` as a reserved alias (MC8 row 5). It is a namespace like any other (MC13), so the lexer needs no change; the display decorates it the way it decorates every prefix. Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 2). |
| PN2 | A bare top-level function in a library is deprecated: it still works and is private, with a warning `deprecated-private` ("write `h:j_oin`; bare top-level functions in a library are deprecated"). The repository's gate treats the warning as an error, so its own libraries migrate at once. After one release the warning becomes an error (a new MC8 row). Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 4): helpers are hidden apart from bare functions, so only a bare one warns; `xetal migrate FILE` rewrites a library's bare functions to `h:`, and a test fails the gate on any library here that still warns. |
| PN3 | A bare top-level function in an app stays an error; its message names both choices: "write `u:h_alf` (the program's) or `h:h_alf` (a helper)". Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 4). |
| PN4 | A library's globals: a library may export a `!` variable (`l:acc! := 0`) beside its constants (`l:pi := 3.14159`); a program reads both through its alias (`a:acc!`, `a:pi`). Only the library assigns its global, at its top level or in its own functions (`l:acc! := l:acc! + n`), as a program assigns its own `n!`; a program changes it through the library's functions. In a program, binding or assigning an imported name (`a:pi := 3`, `a:acc! := 0`, at the top level or in a function) is `error[imported-name]`: "a:acc! belongs to the library imported as a:; read it here, and change it through that library's functions". A prefixed name never becomes a local: a function assigns only a prefixed `!` variable its file's top level defines (`h:y! := x` in a function with no top-level `h:y!` is `error[bad-binding]`), and a prefixed constant is bound once, at the top level. Decided with the user, 2026-11-28 (steps 228, 234). |
| PN4 | Importing an `.xtl` file that defines no `l:` name, function or variable, is an error (a new MC8 row): "library Name exports nothing; mark its exports with `l:`". A library's own imports do not count; they are private to it (MC6). Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 3). |
| PN5 | A bare top-level variable in a library stays private, with no warning: built-ins are functions or quad names, so a variable cannot collide with one. `h:` is allowed for variables too, and recommended where it makes a library's private state easier to see. Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 2). |
| PN6 | Unchanged: local functions inside a lambda are bare and scoped to it (`c_ap := { ... }`), and one named like a built-in shadows it with the L7 warning. Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 4): a lambda's local named like a library helper is its own, and `xetal migrate` leaves it bare. |
| PN7 | What a file offers, its interface, is its exports for a library (`l:` names) and its `u:` names and bare variables for an app; `h:` names are never part of it. The interface is what `xetal type FILE` lists, what `xetal doc` documents, and what anything that later loads a program (a notebook, a REPL session started from the file) exposes. Inside the file, `u:`, `l:` and `h:` names are all visible alike. So in an app `h:` has a testable effect today: an `h:` helper runs exactly as a `u:` function would, and does not appear in `xetal type app.xtl`. An app with no `u:` names (only `h:` helpers, or only expressions) is legitimate: a script with no interface. Decided with the user, 2026-10-07 (docs/private-names.md); implemented (Saga 38 step 2). |

Example:

```
# Combinators.xtl  (a library)
l:K_ := { x _u -> x }
l:B_ := { f_ g_ x -> f_ g_ x }
```

```
# life.xtl  (a program)
"c:" u_se< "Combinators"     # Combinators' l: is c: in this file
u:l_ife := { ... }
c:K_ 1 2
```

Macro-phase errors (MC8), reported before anything runs with the
file, span and the letters as written in that file:

| #  | Condition | Example |
| -- | --------- | ------- |
| 1  | library not found (installed name or path) | `"c:" u_se< "Combinatorz"` |
| 2  | import cycle (the chain is shown) | A uses B, B uses A |
| 3  | missing alias | `u_se< "Combinators"` |
| 4  | malformed alias | `"c" u_se< "A"`, `"3:" u_se< "A"` |
| 5  | reserved alias | `"u:" u_se< "A"`, `"l:" u_se< "A"`, `"h:" u_se< "A"` (PN1) |
| 6  | one letter for two libraries in one file | `"c:"` used for A and for B |
| 7  | one library under two letters in one file | A imported as `c:` and as `k:` |
| 8  | a library defines `u:` names | `u:f_ := ...` in a used file |
| 9  | a program defines `l:` names | `l:f_ := ...` in the main file (standalone library runs may be allowed later) |
| 10 | unknown namespace letter in a file | `s:u_nion` without an `"s:"` import |
| 11 | name not defined by the library (near matches listed) | `c:Z_` |
| 12 | the same function name defined twice at top level of a file | `l:f_ := ...` twice |
| 13 | `u_se<` anywhere but a top-level statement | inside a lambda or parentheses |
| 14 | unknown macro | `x_yz< "a"` |
| 15 | wrong argument shapes (both must be strings) | `c u_se< "A"`, `"c:" u_se< 3` |
| 16 | a top-level expression in a library (it would print on import) | `1 + 2` in a used file |
| 17 | a system macro's argument malformed (MC14, MC16) | `"c" i_f< "1"`, `" " e_ach< "$w"` |
| 18 | a macro defined outside a macro library's `m:` exports, an `m:` export without `<`, or `l:` names in a `.xtlm` (MC10) | `u:f_< := ...`, `m:f_ := ...` |
| 19 | a macro that does not give text, or fails when run (MC23) | `m:b_ad< := { a b -> 3 }` |
| 20 | a macro's expansion imports a library (MC23) | a macro giving `"c:" u_se< "A"` |
| 21 | an `h:` name used from another file (PN1; reported as row 11, not defined by the library) | `m:j_oin` where Svg's `j_oin` is `h:` |
| 22 | a library that exports nothing (PN4; `library-exports-nothing`) | `u_se<` of a file with only `h:` definitions |
| 23 | a bare top-level function in a library, after one release (PN2; a `deprecated-private` warning until then; not yet implemented) | `j_oin := ...` in `lib/Svg.xtl` |

Row 12 narrows M1: rebinding stays allowed for variables, but a
top-level function name is defined once per file, so a library's
interface is unambiguous.

## 14a. Combinators

| #  | Decision |
| -- | -------- |
| CB1 | The standard library `Combinators` holds every bird Raymond Smullyan names in *To Mock a Mockingbird* that type-checks, each spelled as its letter (`l:K_`, `l:S_`); a digit follows the letter (`l:B_1`, the function B1 by D-8), a star is `s` (`l:C_s` for C*, `l:C_ss` for C**), the Bald Eagle's hat is `h` (`l:E_h`). Each bird's inferred type is pinned by a test. The list is `docs/birds.md`. Decided with the user in the combinators saga (spellings for the variants proposed in its first step). |
| CB2 | Y is in the library by recursion, `l:Y_ := { f_ -> f_ l:Y_ 'f_ }`, typed `(a -> a) -> a`, which works because a function's parameter is lazy. The birds that apply an argument to itself (L, M, M2, U) and the textbook Y have no finite type; they are in an untyped demo, run with `--untyped`. |
| CB3 | A second standard library, `Maybe`, Church-encoded (`n_othing`, `j_ust`, `b_ind` and helpers), shows a monad in the language as it is. Its higher-order functions take the function first, as a quoted operand, like `'+ r_/ A`, so a chain reads right to left: `-1 m:o_r 'g m:b_ind 'f m:b_ind m`. Church encoding types a maybe only by use: a `j_ust` built on its own does not fix the empty case's type, so a mismatched default is caught once the maybe can be either case (from a guard, say); named types would close that gap. |
| CB4 | `xetal type FILE` on a library (a file that names `l:`) checks it on its own, as it is loaded when imported, and prints the type of each export, written `l:` as in the file; private names and imported libraries are not listed. |
| CB5 | The standard macro library `Combinators.xtlm` sits beside `Combinators.xtl`, so one alias reaches both (MC11): `"u:f_ib" c:Y_< "{ ~s_elf n -> ... }"` defines `u:f_ib` by writing its name in place of the lambda's first (self) parameter (named recursion tied when the program is expanded; a statement of its own; a lambda with a self parameter and at least one more, else `bad-macro-argument`); `"f" c:B_< "g"` writes the Bluebird as one lambda, `{ f g _r }`. The self name is replaced as a whole word everywhere in the body, so a nested lambda that rebinds it is not supported (proposed limit). Proposed in the macros lane (2026-10-04), to confirm with the user. |

## 15. Queue of open questions

Optional, later: a spelling for axes above 9; an explicit `_`
wildcard parameter (`{ x _ -> x }`); count-from-the-end axes; raw strings `r"..."`; Unicode text as a
library type; nested arrays (A7); checked `::` signatures (T4);
complex numbers via the same type-extension mechanism (literal
`3j4`, currently a lex error, reserved for them); system I/O (see
below).

System I/O (discussed with the user, names to be decided): modern APLs
use a few named system functions for whole files (Dyalog's quad NGET /
NPUT, BQN's FChars / FLines), an FFI for native libraries (Dyalog's
quad NA, BQN's FFI) and networking as a library on top; shared
variables (quad SVO) are the older mechanism. For X_eTaL: file
functions in the quad namespace (text and bytes, read and write), and
`[]S_VO` reserved for shared-variable-style channels to special
facilities (graphics, a Rust dynamic library), the escape hatch a
networking library would build on; in the web demo, files map to the
browser's local storage.

Text beyond code points (docs/xetal-strings.md, 2026-11-29). Decided
(D221): one text model and no bytes (ST6), file encodings (ST7),
`[]U_CHAR` for any code point (QD7); (D222) glyphs (ST8). Planned:
normalizing string literals to NFC. Decided (the user, step 242):
`d_isplay` measures display width (frames line up) and the columns of a
character matrix are not realigned, a character matrix being also lines
of text already laid out.
Still open, to decide with the user: normalization beyond literals
(files, comparing and searching); a
way to read a file's bytes as an Int vector of 0 to 255, so decoders
could be written in X_eTaL (numbers, not a byte type); a compact
in-memory form for character arrays (one, two or four bytes per item,
as Python does), invisible to programs.

## 16. Style guide (conventions; `xetal lint` checks the names)

These are conventions, not rules: decoration, never case, decides what
a name is, so a name that breaks them still works. `xetal lint` checks
by default only the one that misleads a reader, a mutable variable
named like a constant (`Count!`, lint `mutable-constant`); the case of
function and variable names is checked only on request
(`xetal lint -W pedantic`: `function-name-case`, `upper-case-name`).
Relaxed with the user, 2026-10-10. The `!` suffix is checked: a
function that calls an effect (a `!` built-in or `!` function) itself
is named with `!` (`missing-bang`, on by default; a `!` function it is
passed is its caller's effect, decided with the user 2026-10-11), and
a `!` function that could have none is `needless-bang` (pedantic).

Only camelCase can express multi-word names: snake_case is impossible
(variables have no `_`, a function name has exactly one) and
kebab-case lexes as subtraction.

| Kind | Convention | Example |
| ---- | ---------- | ------- |
| variable | lowerCamel | `boardSize`, `n`, `x` |
| function | lowerCamel, first letter underlined | `n_extGen`, `r_ev` |
| combinator (bird) | capital, then any lowercase variant mark | `K_`, `S_`, `c:B_`, `C_s` (C*), `E_h` |
| constant | UpperCamel | `MaxSize` |
| type (future) | UpperCamel | `Board` |
| library (file `Name.xtl`) | UpperCamel | `Stats`, `Combinators` |
| library alias | short lowercase | `"s:" u_se< "Stats"` |

Recommended function-name suffixes:

| Suffix | Meaning | Example |
| ------ | ------- | ------- |
| `?` | predicate, returns Bool (instead of an `is` prefix) | `e_mpty?` |
| `!` | has a side effect (I/O, clock, randomness) | `p_rint!` |
| `/` | reduce-like, collapses an axis | `r_/`, `m_ax/` |
| `\` | scan-like, running results | `s_\` |
| `~` | approximate or tolerant | `e_q~` |

No `$` suffix for functions that produce text, for now (decided with
the user): they are named plainly, like `f_ormat`.

A function of one or two arguments is called `f x` or `x f y`; a
function of three or more takes a tuple and names its parts in a
pattern, `{ (a, b, c) -> ... }`, called `f (a, b, c)`: one call, no
nesting of applied groups (`((a f b)_ c)_ d`), and a wrong number of
arguments is a type error. Currying past two arguments is for a partial
application on purpose (docs/several-arguments.md; decided with the
user, 2026-11-08).

In a comment, backquotes mark X_eTaL code, drawn decorated
(`` `'+ r_/ v` ``); a shell command, a path or other text that is not
X_eTaL goes in double quotes, drawn as written: `# run with "just show
demos/tour.xtl"`.

## 17. Examples

Names other than `r_/`, `o_-`, `r_ev`, `n_eg` are placeholders.

```
x := 3
x^2 + 4^2                        # 25
v := 1 2 3 4
'+ r_/ v                         # 10: reduce by plus
u:s_um := r_/ '+                 # partial application: sum
u:s_um v                         # 10
1 o_- M                          # rotate M's rows by 1 (leading axis)
1 o_-_2 M                        # rotate along axis 2
u:s_quare := { _r * _r }         # shorthand lambda
u:s_quare := { x -> x * x }      # named-parameter lambda
u:h_yp := { a b -> (a^2 + b^2)^0.5 }
3 u:h_yp 4                       # 5.0
u:n_ow! := { @ -> s_ysclock! @ } # niladic, an effect (!)
u:n_ow! @
count! := 0                      # mutable variable
count! := count! + 1
```

The birds, in named-parameter form:

```
u:I_ := { x -> x }
u:K_ := { x _u -> x }
u:B_ := { f_ g_ x -> f_ g_ x }       # f (g x)
u:C_ := { f_ x y -> y f_ x }         # f y x
u:S_ := { f_ g_ x -> x f_ g_ x }     # f x (g x)
u:W_ := { f_ x -> x f_ x }           # f x x
u:V_ := { x y f_ -> x f_ y }         # f x y
u:T_ := { x f_ -> f_ x }             # f x
u:Y_ := { f_ -> { x_ -> f_ x_ 'x_ } '{ x_ -> f_ x_ 'x_ } }
u:F_ := { ~s_elf n -> n <= 1 ? 1; n * s_elf n - 1 }
(u:Y_ 'u:F_)_ 5                      # 120: Y works because s_elf is lazy (E1)
```

Conway's Life (rule from design.md 6.2: S is the 3 by 3 sum including
the cell, next = (S = 3) + cell * (S = 4)):

```
u:l_ife := { ('+ r_/_12 -1 0 1 o_-_12 _r) { (_l = 3) + _r * _l = 4 } _r }
u:l_ife board
```
