<p align="center">
  <img src="images/xetal-logo-yellow.png" alt="X_eTaL: X underlined, a raised e, T, a raised a, L" width="122">
</p>

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL/">Try it live in your browser</a></b>
  -- the editor, running in WebAssembly: type ASCII, see it decorated, run it
  <br>
  <a href="https://blog.softwarewrighter.com/series/#array-languages">Read the blog series on array languages</a>
  -- posts on X_eTaL and array languages
</p>

# X_eTaL

XeTaL is an experimental, statically typed array language that asks:
what would APL look like if it were designed today for composition,
readability, tooling, and machine learning?

Rather than inventing another collection of syntax, XeTaL explores a
specific design space: APL-style whole-array programming, functional
composition, and shape-aware operations, expressed with ASCII source
that can be rendered typographically without changing the underlying
program.

The goal isn't to replace existing languages. It's to make the powerful
ideas of array programming easier to read, reason about, type-check,
visualize, and experiment with.

In the live demo, type ASCII on the left and watch it drawn decorated
on the right; Run shows the output, Open lists the demos, the classics, the
libraries and your saved files in collapsible groups, and Save keeps them in the browser.
The [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries)
collection is built in too, at a pinned commit (`vendor/libraries`,
`scripts/sync-libraries.sh`): `"e:" u_se< "Equations"` imports it with
nothing saved, its demos are in Open, and an equation's notation call
is typeset in the Rendered pane.
Output appears as it is printed, with Stop while a program runs;
Notebook runs it showing each statement above its output, and Step runs
one statement at a time ([notebooks](docs/notebook.md)). Explore
keeps every part of an expression with the value it had: hover over or
click a part of the rendered text to see its value and type, click a
value to mark its expression, and Tree draws the values as the
expression's tree (a train by its shape); it runs again a moment after
typing stops ([exploring](docs/exploring.md); `xetal explore FILE` in a
terminal). On a
phone the toolbar wraps and the panes stack, and the demo installs as
an app (Add to Home Screen) that works offline.

[![The live demo: the ASCII source, its decorated form, and the types below](images/live-demo.png)](https://softwarewrighter.github.io/X_eTaL/)

<p align="center">
  <img src="images/live-demo-phone.png" alt="The live demo on a phone: the toolbar wrapped, the panes stacked" width="260">
</p>

**eXperimental Extensible Typed Array Language** -- LaTeX reversed,
with the X itself decorated.

> LaTeX uses text to produce typography. X_eTaL uses typography to
> express computation.

X_eTaL is a terse, statically typed, functional array language in the
APL / APL2 / J / BQN tradition, implemented in Rust. It uses no
special glyph alphabet: source is plain ASCII typed on a US keyboard,
and **typographic decoration** changes what an ordinary name means.
An underlined letter makes a name a function, a leading superscript
names its namespace, a subscript gives its axes, and a superscript on
a value is an exponent. The language decisions are recorded in
[`docs/lang-choices.md`](docs/lang-choices.md).


| Raw ASCII     | Displayed as                          | Meaning                              |
| ------------- | ------------------------------------- | ------------------------------------ |
| `x`           | x                                     | the variable `x`                     |
| `r_ev`        | rev, r underlined                     | the built-in function reverse        |
| `o_-_2`       | o-, o underlined, subscript 2         | rotate along axis 2                  |
| `'+ r_/ A`    | quote +, then r/ with r underlined    | reduce A by plus (APL `+/A`)         |
| `u:s_quare`   | superscript u, square, s underlined   | a user-defined function              |
| `l:m_ean`     | superscript l, mean, m underlined     | a library's export, in its own file  |
| `h:j_oin`     | superscript h, join, j underlined     | a helper, private to its file        |
| `m:w_hen<`    | superscript m, when<, w underlined    | a macro library's export             |
| `c:K_`        | superscript c, K underlined           | K from the combinator library        |
| `x^2`         | x squared                             | exponent on a value                  |
| `x^0.5`       | x, raised 0.5 (a middle dot as point) | a decimal exponent: the square root  |
| `_l` `_r`     | APL alpha and omega                   | left / right lambda argument         |
| `_u`          | a thick low line                      | a parameter the lambda never uses    |
| `:=` `;`      | a left arrow, a black diamond         | binding, statement separator         |
| `@`           | @                                     | the Unit value                       |
| `[f_ g_ h_]`  | in square brackets                    | a train: `(f_ x) g_ (h_ x)`          |
| `"ab" "cde"`  | two strings side by side              | a nested vector of two strings       |
| `r"C:\data\x.csv"`, `r#"say "hi""#` | as written | raw strings: no escapes, may hold `"` (with `#`) and span lines |
| `c"n_eg x \|> f_ $h"`, `c#"p_rint! "a""#` | the inside drawn as code: n underlined, a triangle for `\|>`, a small triangle before h | code strings: X_eTaL text for a macro (a pipeline's stages), the same value as a plain string, lexed with the file and checked where the macro takes code (`## takes: @ code`); `c#"..."#` is verbatim |
| `"L" n:e_q< "a + b"` | the strings as one math box after `n:e_q<` in HTML (the pages, the live demo); as typed, in the notation style, in the terminal | a notation: a plain string a macro's library draws (`## takes: notation notation`, `## draws: t_ex<`; golden render-html-notation); the value and the text are unchanged (docs/code-strings.md) |
| `# a plain comment` | APL's lamp, then the text    | a comment, ignored                   |
| `## Twice.`   | a lamp and a thin vertical bar, the text in the doc style | documentation of the definition below |
| `### Sizes`   | a lamp and two heavy bars, the heading in bold | a section heading                |

The reserved prefixes say whose a top-level name is. `u:` is the
program's own: a function an app defines and offers (`u:s_quare`).
`l:` is a library's export, written so inside the library
(`l:m_ean` in `lib/Stats.xtl`); a program that imports the library
names it with its own alias instead (`s:m_ean`). `h:` is a helper,
visible only in the file that defines it, in an app or a library
alike (`h:j_oin`); it is never part of what the file offers, so
`xetal type` and `xetal doc` leave it out. `m:` is a macro
library's export (`m:w_hen<` in `lib/Macros.xtlm`). Any other prefix
is an import's alias (`c:K_`), read-only. A variable needs no prefix
(`limit := 8`). `u:`, `l:` and `h:` cannot be aliases. A
library's function written without `h:` still works but warns;
`xetal migrate FILE` rewrites it. See
[`docs/private-names.md`](docs/private-names.md).

A variable is bound once in its scope (a file's top level, or a
lambda's body with its parameters): `a := 42` then `a := 43` is an
error. A name ending in `!` is one that changes: `count! := count! + 1`.
`_ := expr` runs `expr` and keeps nothing, so it prints nothing. In the
REPL, `[]E_X "a"` unbinds `a` so it can be bound again; a program
cannot use it. A lambda's parameter named like an outer variable
shadows it.

Built-in names are words (`r_eshape`, `t_ally`) so code stays
recognizable; a punctuation mark appears only where it carries APL
meaning (`r_/` reduce, `s_\` scan, `o_-` rotate).

At a glance, versus classic APL:

| Category            | APL                          | X_eTaL                                  |
| ------------------- | ---------------------------- | -------------------------------------- |
| Character set       | APL glyphs                   | ASCII source; Unicode/LaTeX for display |
| Function vs value   | fixed glyph identity         | an underlined letter in the name       |
| Axis specification  | separate glyphs / brackets   | subscript digits, e.g. `o_-_2`         |
| Transpose           | the transpose glyph          | `o_\ A`, `2 1 3 t_ranspose A`          |
| Operators           | `/` `\` `.` etc.             | ordinary curried functions: `'+ r_/ A` |
| Typing              | dynamic                      | static, inferred (Hindley-Milner)      |
| Ambiguous syntax    | resolved by fixed rules      | rejected with an explanation           |
| Core model          | niladic/monadic/dyadic       | curried one-argument functions         |
| Trains              | forks and atops (Dyalog, J)  | `[F G H]` fork, `[F G]` atop           |
| Nested arrays       | APL2 boxes, DISPLAY          | `Box a` types, APL2 DISPLAY printing   |
| Implementation      | C / assembly                 | Rust (CLI + WASM playground)           |

How to read it, on one page: what each decoration says about a name
(function or value, yours or a library's), imports, definitions,
passing a function, axes, powers, lambdas, system names, guards, trains,
and what you type for each. Every sample on it is drawn by `xetal render
--html` itself (`scripts/poster.py`), so it cannot drift from the
language; the [poster as a web page](https://softwarewrighter.github.io/X_eTaL/poster/)
is linked from the live demo too.

[![XeTaL syntax you can see: name decorations, importing a library, definitions, applying vs. passing functions, axes, power, lambdas, system names, the ? symbol, ASCII input vs. the rendered form, and trains](images/xetal-syntax-poster.png)](https://softwarewrighter.github.io/X_eTaL/poster/)

The acceptance test is Conway's Life in one line
(`spec/integration/life-blinker.case`, checked against the sw-apl
APL\360 reference); `just life` runs `demos/life.xtl`, which steps a
blinker and a glider with it:

```
u:l_ife := { ('+ r_/_12 -1 0 1 o_-_12 _r) { (_l = 3) + _r * _l = 4 } _r }
```

That is the line as typed. Here it is drawn decorated, as `just pp`
shows it, with each part explained (generated by `xetal diagram` from
[`docs/diagrams/life.notes`](docs/diagrams/life.notes); every callout is
anchored to the tokens it points at):

![The Life line decorated, with callouts explaining each part, read right to left](images/life-annotated.svg)

Read right to left: rotate the board by every offset in `-1 0 1` along
axes 1 and 2, giving a 3 by 3 arrangement of boards, and sum over those
two axes, giving S, each cell plus its neighbors. The inner function
gets S as its left argument and the board as its right, and computes
`(S = 3) + board * (S = 4)`: a cell lives next when S is 3, or when it
is alive and S is 4.


## The name

Say it **Ecks-e-tal**, as the file type `.xtl` is said eks-tee-ell.
Spell it with the logo (an underlined X, a raised e, T, a raised a, L)
where it can be drawn, `X_eTaL` in plain ASCII, XeTaL in a sentence,
and `xetal` for the binary and the code. [`docs/name.md`](docs/name.md)
lists every spelling and why the logo is itself XeTaL (`X_ e:T a:L`).

## Seeing it

Source is typed as ASCII and shown decorated. `xetal edit FILE` puts
the two side by side, with the types (or the first error) below as
you type, the results on Ctrl-R (or F5) and the lint report on Ctrl-L (again
to make its fixes); typing a name opens a completion list under the
cursor, and Tab takes the chosen one (docs/input.md). The same editor
runs in the browser: the live demo's Terminal button (or its address
with `#tui`) opens a shell there, the file in the editor, the keys as
here; Ctrl-Q quits to its `$` prompt, where `xetal` and its commands
run as at a terminal (`xetal run life.xtl`, `xetal repl`, `ls`,
`help`), and `exit` returns to the three panes with the file.
`xetal edit FILE --screen --keys '1 + 2<C-r>'` prints the editor's
screen after those keys as text, the screen the browser shows after
the same keys. Tab moves between the panes (the
current one has a thick border) and Ctrl-T zooms it to the full
screen and back:

![xetal edit: the ASCII source on the left, its decorated form on the right, results below](images/editor.png)

`just tour` runs the commented language tour, `demos/tour.xtl`, as a
notebook: each statement decorated, followed by its output. A part of
it (the full output is on the [tours page](docs/tour.md)):

![Part of the language tour: each statement decorated and followed by its output](images/tour-excerpt.png)

`just slow-show FILE` does the same with a pause after each statement,
for watching; here is the whole tour as it scrolls by (also as a
smaller, sharper [WebM video](videos/tour.webm)):

![The language tour running as a notebook, scrolling by](videos/tour.webp)

## Status

[`docs/status.md`](docs/status.md) is the generated table of what works
today: every built-in, language decision and standard library, marked
works, partial or planned, with the spec cases behind it (regenerated
by `just status`, checked by the gate), and [`docs/asks.md`](docs/asks.md)
says where each ask from the sibling repositories stands;
`just check-live` fetches every live-demo link in the six repositories'
READMEs and reports any that no longer serve a page. In short:

Early, and specified by its test suite as it is built. Working: the
whole pipeline (lexer, parser, formatter, Core, Hindley-Milner type
inference, a strict evaluator), dense 1-origin arrays with strings,
scalar extension and the structural built-ins, the higher-order
built-ins (reduce, scan, each, table, inner product, compose, swap,
power), search, order and random built-ins, rotate, reverse and axis
subscripts on any function, function power (`f_^3`), the Life
one-liner, trains (forks, atops, hooks with the tacks, and errors
that say what the train means where it fails), replicate (`r_eplicate`),
encode and decode, catenate along any axis (`c_at_2`), transpose (`o_\`
reverses the axes, `t_ranspose` permutes them, `o_\_23` swaps two), whole-array match
(`m_atch`), nested arrays (string strands, `e_nclose`, `d_isclose`,
`p_artition`, `m_ap`, printed as APL2's DISPLAY, `d_isplay`, `--box`,
`--ascii`), files, the keyboard and numbers as text (`[]N_GET`,
`[]N_PUT`, `[]R_EAD`, `f_ormat`, `n_umbers`), trigonometry, pictures
(`[]G_RID` grids and `[]P_ATH` paths as SVG, animated by frames,
shown with `[]S_HOW`), the system macros (source written for you,
shown by `xetal expand`, laid out as a program when it is long,
themselves written in X_eTaL in
`lib/System.xtlm`: `i_f<`, `u_nless<`, `e_ach<`, `f_ormat<`, `d_bg<`,
`c_heck<`, `a_ssert<`, `p_anic<`, `u_nreachable<`, `l_ine<`, `f_ile<`, `i_nclude<`, `c_fg<`,
`e_rror<`), macro
libraries of your own (`.xtlm` files: a macro is a function from the
source text on either side of its call to the source that replaces
it; the text names the library's own functions as `m:`, which becomes
whatever alias the caller imported the library under), and libraries imported with `u_se<`: the
standard libraries `Stats`, `Combinators` (Smullyan's birds), `Maybe`,
`TTTML` (a machine that learns tic-tac-toe), `Turtle` (turtle
graphics as arrays), `Geometry3D` (points in space as arrays:
rotations, a projection, faces ordered for painting), `Svg` (pictures
as SVG text, every tag written for you) and the macro library `Macros`
(an example) are built in. The decorated views: `xetal render
--color`, streaming notebook runs laid out as an APL session, the
editor, a REPL that draws each line decorated as you type, and
annotated diagrams, and a live web demo. What comes next is in
[`docs/plan.md`](docs/plan.md).

## Prerequisites

- [Rust](https://rustup.rs) via rustup, which builds with the version
  `rust-toolchain.toml` names (`rustup toolchain install` once
  installs it)
  ([`docs/toolchain.md`](docs/toolchain.md): moving it after `rustup
  update`), and
  [`just`](https://github.com/casey/just) (`brew install just` or
  `cargo install just`): enough to build, run and edit programs.
- For the live demo in the browser: the WebAssembly target and
  [trunk](https://trunkrs.dev):
  `brew install trunk` or `cargo install trunk` (the toolchain file
  brings the WebAssembly target).
- For the full pre-commit gate (maintainers): `reg-rs` (the CLI
  goldens), `sw-checklist` and `sw-markdown-checker`; Emacs for the
  literate documents; vhs, ffmpeg and ImageMagick to regenerate the
  screenshots and the video; Google Chrome for the live demo's
  screenshot; Node.js with KaTeX (`cd tools/katex && npm ci`) to check
  every line's LaTeX and draw the gallery (`scripts/latex-gallery.sh`).

Vendoring X_eTaL into another repository: `xetal --version` and the
live demo's footer report the commit they were built from, found with
`git` where they are built, which inside another repository is that
repository's commit. Set `XETAL_BUILD_SHA` (and, if wanted,
`XETAL_BUILD_HOST` and `XETAL_BUILD_TIMESTAMP`) when building to report
the vendored commit instead.

## Quick Start

New to X_eTaL? [`docs/literate/beginner.org`](docs/literate/beginner.org)
is a fifteen-minute start.

With [`just`](https://github.com/casey/just) installed (`just` alone
lists the tasks):

```bash
just tour                                       # the language tour, each line with its output
just eval "'+ r_/_2 2 3 r_eshape r_ange 6"      # row sums: 6 15
just life                                       # Life: a blinker and a glider
just repl                                       # drawn decorated as you type; Up/Down history; Ctrl-D ends
just show demos/stats.xtl                       # a program using the built-in Stats library, as a notebook
just show demos/combinators.xtl                 # Smullyan's birds from the built-in Combinators library
just show demos/tacit.xtl                       # tacit programming: each function pointed and point-free
just show demos/monads.xtl                      # the Maybe monad: safe division chained by bind
just tttml                                      # TTTML: learns tic-tac-toe by playing itself (optimized build)
just tttml-train                                # TTTML: train, then save the model in work/tttml.model
just tttml-play                                 # TTTML: play the saved model; you are X, type squares 1 to 9
just draw demos/classics/life-drawn.xtl         # Life animated, as SVG pictures opened in the browser
just pp demos/factorial.xtl                     # print a file decorated and highlighted
just edit demos/life.xtl                        # ASCII left, decorated right
just serve                                      # the live demo locally, at http://127.0.0.1:8490/
just pages                                      # build the live demo into pages/ (just publish puts it on gh-pages)
```

At the REPL (and in the live demo's terminal), a line starting with `)`
is a workspace command, as in APL: `)fns` lists the functions you have
defined with their types, `)vars` your variables, and `)def u:f_` shows
a definition drawn, with its doc comment and type:

```
u:f_ := { a b -> a + (10 * b) }
)fns                     # u:f_ : Num a => a -> a -> a
)def u:f_                # the definition drawn decorated, then its type
```

`just run` and `just eval` pass flags through to `xetal`
(`just run --echo FILE`). Without `just`, build with
`scripts/build-all.sh --release` and call `./target/release/xetal`;
the [M0 and M1 tour](docs/tour-m0-m1.md) walks through every stage
(`lex`, `render`, `parse`, `fmt`, `core`, `type`, `eval`).

## Fonts

Use **JuliaMono**, a free monospace font that has every character the
decorated display uses (the combining underline, small raised letters
for namespaces, raised digits for powers and exponents, APL's lamp,
alpha and omega, arrows, the diamond and the math signs), with its
underline under the letter, all raised digits at one height, and 0,
O, 1, l and I all distinct. It comes from the Julia language community
but is an ordinary font; Julia is not needed. On macOS:

```bash
brew install --cask font-juliamono
```

(or from the [JuliaMono releases](https://github.com/cormullion/juliamono/releases);
[docs/fonts.md](docs/fonts.md) says how, on every system).

To keep the font you like, set JuliaMono as its fallback: VS Code's
`"editor.fontFamily": "'Fira Code', JuliaMono, monospace"`, or in
iTerm "Use a different font for non-ASCII text" (Settings, Profiles,
Text) set to JuliaMono.

Thirteen free fonts, measured from their files
([docs/fonts.md](docs/fonts.md) has the full table and the fonts left
out):

| Tier | Fonts | What it means |
| ---- | ----- | ------------- |
| 1 | JuliaMono, Noto Sans Mono | every character, the underline under its letter |
| 2 | DejaVu Sans Mono, Hasklig, Source Code Pro (and SauceCodePro, its Nerd Fonts build) | DejaVu has every character but draws the underline beside its letter in browsers and VS Code; the others borrow eight characters, the underline among them |
| 3 | Fira Code, JetBrains Mono, Hack, Inconsolata, Roboto Mono, Ubuntu Mono, Terminus | borrow many characters: the namespaces' raised letters, the underline, and often APL's |

[The comparison page](https://softwarewrighter.github.io/X_eTaL/fonts/)
shows any four side by side, in your order: the same program drawn
and typed, the look-alike characters, and every character the drawn
form uses, with what a font lacks outlined in red.

![JuliaMono, Noto Sans Mono, DejaVu Sans Mono and Source Code Pro side by side](images/fonts-complete.png)

## Documentation

- [The blog series on array languages](https://blog.softwarewrighter.com/series/#array-languages)
  -- posts on X_eTaL and array languages
- [The Rosetta stone](https://softwarewrighter.github.io/X_eTaL/rosetta/)
  -- the same idiom in six array languages on a stone that rolls
  through the idioms while its halves turn through the languages; an
  X_eTaL program drawing SVG, the page only carrying your drags
  ([how it works](docs/rosetta.md))

  ![The Rosetta stone at rest, with its top half turning, and mid-tumble](images/rosetta-three.png)
- [The library documentation](https://softwarewrighter.github.io/X_eTaL/doc/)
  -- every standard library and macro library (`System.xtlm` among
  them), the built-ins, and every bundled demo and example library
  (Life, the TTTML game, the tour, the Rosetta stone's `Stone`,
  `userlibs/Greetings`), each name drawn with whose it is (`l:` a
  library's export, `h:` a helper, private to its file, `u:` a
  program's own): each item with its type, doc comment,
  examples, source drawn decorated and where it is used, every macro
  call with its expansion, every name linked, and a search by name or
  by type (`Num a => a -> a -> a` finds `+` and `m_ax`). Made by
  `xetal doc` (below); `just doc` rebuilds it into `pages/doc`.
- [`docs/learn-xetal.md`](docs/learn-xetal.md) -- Learn X_eTaL in five
  minutes: one short runnable program, read top to bottom (functions
  and currying, partial application, tuples and their limits)
- [`docs/all-about-functions.md`](docs/all-about-functions.md) -- how
  functions take their arguments: one or two (a right one, sometimes a
  left one), `@` for none, a tuple for three or more; how a line is
  grouped, currying and partial application, lambdas (`_r`, `_l`,
  `_u`, named parameters), named functions and functions in variables,
  which form to prefer, the rare forms and the errors
- [`docs/several-arguments.md`](docs/several-arguments.md) -- calling a
  function of several arguments three ways: written out, a macro of
  your own (`userlibs/Apply.xtlm`), and a tuple, the idiom
- [`docs/terminal.md`](docs/terminal.md) -- interactive programs: lines,
  keys and events read, colors and placed text, the same at the command
  line and in the live demo, and `xetal-play` for a page of your own
- [`docs/cli-example.md`](docs/cli-example.md) -- a command-line
  program (`demos/cli/head.xtl`): a shebang, its arguments as `[]ARGS`,
  a `-N` flag with a default, `-h` and `--help`, a usage message
- [`docs/try-catch.md`](docs/try-catch.md) -- errors raised and caught:
  `[]S_IGNAL`, `[]T_RAP` and its handler's answers, cleanup, the
  `t_ry<` macros, and a program that answers bad input without failing
  (`demos/cli/greet.xtl`), and exiting with a status (`[]E_XIT`)
- [`docs/functions-mutating-globals.md`](docs/functions-mutating-globals.md)
  -- how a function changes a global (`h:n!`, not `n!`), the error and
  the lints that catch the wrong way, and passing state instead
- [`docs/debugging.md`](docs/debugging.md) -- debugging a program from
  VS Code, Emacs or Neovim with `xetal dap`, or in the terminal with
  `xetal debug FILE`: breakpoints, the stack, variables, watches, the
  array viewer, and stepping back in time
- [`docs/exploring.md`](docs/exploring.md) -- the expression explorer:
  every part of an expression with the value it had, as a list or a
  tree, run again as you type, in the live demo (Explore) and in the
  terminal (`xetal explore FILE`)
- [`docs/debugger-plan.md`](docs/debugger-plan.md) -- the time-traveling
  debugger (DAP, the terminal, the live demo) and
  [`docs/editors-plan.md`](docs/editors-plan.md), X_eTaL in Emacs,
  JetBrains, VS Code and Zed
- [`docs/tour.md`](docs/tour.md) -- the language tour and the milestone
  tours (M0 to M6)
- [The literate documents as web pages](https://softwarewrighter.github.io/X_eTaL/literate/)
  -- the Org documents below exported to HTML, with an index
- [`docs/literate/beginner.org`](docs/literate/beginner.org) -- start here:
  X_eTaL in fifteen minutes, from typing ASCII and seeing it drawn to a
  train and a library import
- [`docs/literate/tour.org`](docs/literate/tour.org) -- the language tour
  as a literate Org document, every block run and its result recorded
  (`docs/emacs/`: `xetal-mode`, which colors `.xtl` and `.xtlm` files
  and draws names as rendered while the file stays ASCII, and `ob-xetal`
  for Org Babel)
- [`docs/literate/hello.org`](docs/literate/hello.org) -- a library of
  your own: write `userlibs/Hello.xtl`, import it, call it
- [`docs/literate/macros.org`](docs/literate/macros.org) -- macros,
  source that writes source: the system macros (`i_f<`, `u_nless<`,
  `e_ach<`, `f_ormat<`, `d_bg<`, `c_heck<`, `a_ssert<`, `p_anic<` and those that
  ask the compiler), seeing an expansion with `xetal expand`, and macro
  libraries of your own (`.xtlm`)
- [`docs/literate/life.org`](docs/literate/life.org) -- Conway's Life,
  the one line built up a piece at a time
- [`docs/literate/libraries.org`](docs/literate/libraries.org) -- what a
  library is, and the standard libraries (Stats, Maybe, Combinators,
  TTTML) at work
- [`docs/literate/birds.org`](docs/literate/birds.org) -- the Combinators
  library run as you read: Smullyan's birds, with diagrams of the key
  definitions
- [`docs/literate/tttml.org`](docs/literate/tttml.org) -- TTTML, a machine
  that learns tic-tac-toe by playing itself, as a literate program over the
  `TTTML` library
- [`docs/literate/rosetta.org`](docs/literate/rosetta.org) -- the Rosetta
  stone built up from its two libraries: the geometry and its pictures,
  the three carousels, the quarter turn, the state machine, the attract
  tour
- [`docs/literate/classics.org`](docs/literate/classics.org) -- classic APL
  programs (Pascal's triangle, Life, turtle graphics) run as you read, with
  their pictures; the animated ones play on the web page
- [`docs/literate/hanoi.org`](docs/literate/hanoi.org) -- the Tower of Hanoi
  three ways: recursion, currying with the combinators, and every move at
  once from the bits of the move number, checked to agree and drawn
- [`docs/literate/trains.org`](docs/literate/trains.org) -- trains beside
  the Combinators birds that do the same (Bluebird and atop, Starling and
  hook, Phoenix and fork), checked to agree, and how to read a train's
  errors
- [`docs/literate/type-errors.org`](docs/literate/type-errors.org) --
  type errors, read: the common mistakes (Int and Float mixed, a box,
  a function waiting for an argument or missing its quote, a Float as
  a condition, a name bound twice), the error each gives and the fix
- [`docs/literate/tuples.org`](docs/literate/tuples.org) -- tuples and
  patterns: a state of several arrays as one value, an optimizer's
  state packed by position and then as a tuple taken apart by name,
  and the Rosetta stone's state before and after
- [`docs/literate/xtln.org`](docs/literate/xtln.org) -- data files:
  entries written with `[]X_PUT`, read back with their types by
  `[]X_GET`, imported with `d_ata<`, and lists of text with `[]L_IST`
- [`docs/literate/duck.org`](docs/literate/duck.org) -- swimming ducks by
  rotate, and joining frames along axis 2 two ways: a recursion, and
  `c_at_2`
- [`docs/reference.md`](docs/reference.md) -- every built-in function, with
  examples (and, for the ones that work along an axis, the default axis,
  axis 1 written out, and another axis)
- [`docs/errors.md`](docs/errors.md) -- every error and warning code,
  with an example message and the spec case or golden that shows it;
  how an error says where (file, line, column, the line underlined),
  why (where each type came from) and what to write instead
- [`docs/idioms.md`](docs/idioms.md) -- everyday idioms in X_eTaL beside Java,
  JavaScript, Python, C++ and Rust, and beside GNU APL, J, BQN, ngn/k
  and Uiua (the array table is the Rosetta stone's data, generated)
- [`docs/classics.md`](docs/classics.md) -- the classic APL programs
  (Pascal's triangle, Life, tic-tac-toe, ...) as commented X_eTaL notebooks
- [`docs/leetcode.md`](docs/leetcode.md) -- LeetCode problems answered the
  array way, with the cousins the same arrays answer
- [`docs/dogfooding.md`](docs/dogfooding.md) -- the language features and
  fixes the demos asked for: added, planned, and friction kept for now
- [`docs/permission-response.md`](docs/permission-response.md) -- XeTaL's
  answers to ngn's [Array Language Implementation Permission
  Request](https://ngn.codeberg.page/funny/reg.html)
- [`docs/notebook.md`](docs/notebook.md) -- notebooks: a program shown
  a statement at a time, its output under each, and stepping, in the
  live demo, on the command line and in the literate documents
- [`docs/wish-list.md`](docs/wish-list.md) -- ideas the language could
  use that no saga plans yet, prioritized and sized (ideas, not
  commitments)
- [`docs/name.md`](docs/name.md) -- how to say XeTaL (Ecks-e-tal) and
  every way it is spelled
- [`docs/why-another-language.md`](docs/why-another-language.md) --
  XeTaL fills in the [Programming Language
  Checklist](https://www.mcmillen.dev/language_checklist.html)
- [`docs/xetal-apl-skeptics-response.md`](docs/xetal-apl-skeptics-response.md)
  -- XeTaL plays the APL Wiki's complaint-bingo card
  ([Humor](https://aplwiki.com/wiki/Humour))
- [`docs/input.md`](docs/input.md) -- how to type X_eTaL expressions
- [`docs/birds.md`](docs/birds.md) -- the aviary: Smullyan's combinators,
  which type-check, and how the `Combinators` library spells them
- [`docs/lang-choices.md`](docs/lang-choices.md) -- the language decisions
- [`docs/PRD.md`](docs/PRD.md) -- product requirements and milestones
- [`docs/design.md`](docs/design.md) -- language design and decisions register
- [`docs/architecture.md`](docs/architecture.md) -- components, pipeline, testing
- [`docs/plan.md`](docs/plan.md) -- implementation plan and retrospectives
- [`docs/chronology.md`](docs/chronology.md) -- a chronology of the
  ecosystem: each problem, the decision, what was built, and what
  using it taught
- [`docs/private-names.md`](docs/private-names.md) -- the `h:` namespace
  for file-private helpers, the plan and its migration
- [`docs/rosetta.md`](docs/rosetta.md) -- the Rosetta stone: idioms compared
  on an impossible rotating object, a demo written in X_eTaL (planned)
- `docs/research.txt` to `docs/research5.txt` -- archival design research

## Checking style and suspicious code: xetal lint

`xetal lint` checks a program or library against named lints, as
`cargo clippy` checks a crate (docs/lint.md). Each lint is in a group
(`style`, `suspicious`, `pedantic`, ...) and has a level: `allow`,
`warn` or `deny`; a denied finding makes the command fail. On by
default: a shadowed built-in, a parameter or local nothing uses (write
`_ := expr` to keep a value for its effect), a mutable variable named
like a constant, a function that calls an effect (`p_rint!`) without a
`!` in its own name, a lambda that only passes its arguments on to a
named function (`'{ x -> n_eg x } e_ach v` is `'n_eg e_ach v`), a
macro call whose text reads a name the macro binds itself without
`[]G_ENSYM` or `## binds:` (your `x` captured by the macro's); the
case of names is checked with `-W pedantic`. Code a macro writes is
not yours to fix, so a finding there is reported only on request
(`-W macro-internals`, or `-W unused-anaphor` for a name the macro
binds for your text that it never reads).

- `xetal lint FILE` prints each finding on stderr with its place,
  `warning[mutable-constant]: ... at FILE:4:11`.
- `xetal lint -D style FILE` makes the style findings errors;
  `-A`, `-W` and `-D` take a lint, a group or `all`.
- `xetal lint --list` lists the lints; `xetal lint --explain LINT`
  says what one checks, why, and shows an example.
- `xetal lint --fix FILE` rewrites the file with the fixes that can be
  made surely (`'{ x -> n_eg x }` becomes `'n_eg`) and reports what is
  left, if the file is committed as it is (`--allow-dirty`
  otherwise); `xetal lint --format json FILE` writes each finding as
  one JSON object a line on stdout, for editors, its range from
  `line`:`col` to just before `end_line`:`end_col`.
- In the source, `# lint: allow mutable-constant` on its own line
  silences the statement below it, at the end of a line that line, and
  `# lint-file: deny style` sets a level for the whole file.
  `xetal run`, the REPL and the live demo honor these comments too: a
  warning they allow is not printed (a run never fails on a lint).
- In the editors: the live demo's Lint button and `xetal edit`'s Ctrl-L
  show the same report below the source; when findings carry fixes the
  button reads `Fix n` (Ctrl-L again in the terminal) and makes them.

## Documenting your own code: xetal doc

`xetal doc` reads a program or a library the way rustdoc reads a
crate: it expands every macro, follows the `.xtl` and `.xtlm` imports
(and `System.xtlm` when a system macro is called) and builds a
cross-reference of every definition.

- `#` is an ordinary comment. A `##` block directly above a
  definition documents it; a `##` block at the top of a file documents
  the file; `### Title` starts a section. Inside `##`, `code` in
  backquotes is drawn decorated, and `## >> expr` followed by `##`
  lines is an example with the output it prints.
- `xetal doc --out DIR FILE [MORE...]` writes a static site into DIR:
  an index, a page per file (its doc, sections, items with type, doc
  comment, examples, source drawn decorated, where each is used, macro
  calls with their expansions in place), a source page per file, the
  built-ins, and a search by name or by type. Several files make one
  site, each file once.
- `xetal doc --json FILE` prints the same model as JSON.
- `xetal doc --test FILE` runs the file's `## >>` examples and compares
  what they print (each `##` block one session); the gate runs it over
  `lib/`.


```bash
just install                                   # or: just install /some/dir/on/PATH
```

which builds the optimized binary and copies it, with the `x_etal`
link, into `~/.local/bin`. Without `just`:

```bash
scripts/build-all.sh --release
cp target/release/xetal ~/.local/bin/          # any directory on PATH
ln -sf xetal ~/.local/bin/x_etal               # the alias x_etal
```

An installed copy does not update itself: run `just install` again
after pulling changes. The `just` recipes run the optimized build
(`target/release/xetal`), which they rebuild when a source changed
(saying "building xetal...").

With `xetal` on the PATH, `.xtl` scripts run directly:
`./demos/factorial.xtl`.

## Architecture

Component workspaces (`components/<name>/`, each a few small crates)
sharing one `target/` directory:

`base -> lex -> syntax -> core -> types -> eval -> cli / web`

with `render` (raw / decorated / canonical / expanded printers),
`array` (dense arrays and primitive kernels), `hof` (higher-order
built-ins, applying operands through the evaluator), `search`
(search and order built-ins), `axes` (rotate, reverse, axis
subscripts), `system` (files, the keyboard, numbers as text), `view`
(the view model every display draws from: styled,
span-mapped segments, and values laid out as grids), `tui` (the
editor) and `line` (the REPL's line editor) alongside. See
[`docs/architecture.md`](docs/architecture.md).

## Development

Development is test-driven and tracked with
agentrail sagas; see
[`CLAUDE.md`](CLAUDE.md) (also `AGENTS.md`) for the agent workflow and
rules.

```bash
just build                                          # build every component
just test                                           # every component's tests
(cd components/syntax && cargo test)                # test one component
just reg                                            # reg-rs CLI golden tests
just gate                                           # full pre-commit gate
```

Each recipe calls a script in `scripts/` (`build-all.sh`, `gate.sh`,
`reg.sh`, `check-locks.sh`), which work without `just` too. The gate
also runs `scripts/just-smoke.sh`, which runs every recipe (the file
recipes on every demo) and fails on a recipe it has no test for.

## The X_eTaL repositories

The language lives here; programs and libraries written in it, and
native extensions for it, each have a repository of their own:

- [X_eTaL-demos](https://github.com/softwarewrighter/X_eTaL-demos) --
  small programs worth watching: a cellular automaton, fractals, a
  reaction-diffusion texture, a neural network seeing a digit, tokens
  routed to experts in a sparse model
  ([live catalog](https://softwarewrighter.github.io/X_eTaL-demos/)).
- [X_eTaL-games](https://github.com/softwarewrighter/X_eTaL-games) --
  board games, puzzles, simulations and quizzes whose rules are
  array-shaped, each playable on the command line
  ([live catalog](https://softwarewrighter.github.io/X_eTaL-games/)).
- [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries)
  -- libraries written in X_eTaL itself, typed, tested and documented:
  text, sets, number theory, combinatorics, matrices, randomness,
  formatting, dates.
- [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions)
  -- small native Rust libraries for what the interpreter cannot do by
  itself (a clock, hashing, regular expressions, fast linear algebra,
  image files), each used from X_eTaL like any other library.

## Related Projects

- [sw-mlpl](https://github.com/sw-ml-study/sw-mlpl) -- Software
  Wrighter's Machine Learning Programming Language, a Rust array
  language inspired by APL, APL2, J, and BQN.
- [sw-apl](https://github.com/sw-vibe-coding/sw-apl) -- a clean-room
  APL interpreter in Rust modeled on APL\360 and IBM 5100 APL, for
  the terminal, a local service and the browser.
- [web-sw-cor24-apl](https://github.com/sw-embed/web-sw-cor24-apl) --
  browser-based APL environment running the sw-cor24-apl interpreter
  on an emulated COR24 CPU via WebAssembly.

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
