# X_eTaL -- Implementation Plan

Development is driven by agentrail sagas (one active saga in
`.agentrail/`, finished or superseded sagas archived to
`.agentrail-archive/`). Each saga delivers one demonstrable milestone
from `docs/PRD.md`. Every step is strict TDD (Red / Green / Refactor)
and ends with the quality gate (`scripts/gate.sh`) and a commit before
`agentrail complete`.

The language specification for all sagas below is
`docs/lang-choices.md` (decisions made one at a time with the user and
consistency-reviewed). Where an older document or step prompt
disagrees with it, `lang-choices.md` governs. Items it lists as
deliberately deferred are not built until a saga below schedules them.

## Saga 1 -- foundations  [ARCHIVED]

Superseded after step 7, when the language decisions changed the
syntax that later steps assumed. Archived in `.agentrail-archive/`.

| #  | Step slug               | Delivered                                                |
| -- | ----------------------- | -------------------------------------------------------- |
| 1  | workspace-scaffold      | cargo workspace, crate stubs, `xetal --version`, spec-case harness with pending support, pending Life case, reg-rs, `scripts/gate.sh` |
| 2  | life-rule-and-checklist | Life one-liner corrected to Conway's rule (verified against sw-apl); sw-checklist conformance; `xetal-spec` crate |
| 3  | lexer-tokens            | lexer for the earlier syntax (`+^r`, `t_12`, `m.f_`), `xetal lex` |
| 4  | decorated-render        | raw <-> Unicode render and LaTeX output for the earlier syntax, `xetal render`, `docs/input.md` |
| 5  | syntax-proposal         | divergence from the research documented; proposal (superseded) |
| 6  | lang-choices            | decisions Q1-Q28 recorded in `docs/lang-choices.md` |
| 7  | lang-choices-2          | decisions Q29-Q50 and consistency review R1-R6 recorded |

Steps 3 and 4 implement the earlier syntax; Saga 2 revises them.

## Saga 2 -- calculus (M0 + M1)  [DONE]

Goal: the implemented syntax matches `lang-choices.md` and renders
decorated and back losslessly (M0 again); the scalar functional
calculus evaluates (M1): `1 + 2` gives 3,
`u:s_quare := { _r * _r }; u:s_quare 7` gives 49,
`u:s_ub := { _l - _r }; 10 u:s_ub 3` gives 7, and a guarded recursive
factorial works.

| #  | Step slug        | Delivers                                                   |
| -- | ---------------- | ---------------------------------------------------------- |
| 1  | lexer-revision   | lexer to the new token set (names with one underline and a trailing mark, `u:` `c:` `l:` prefixes, `_digits` subscripts, `^` exponents on values, `:=` `->` `?` guards, `~` lazy parameters, quotes, strings, `#` comments, symbol digraphs `!=` `<=` `>=`, macros ending `<`, R2 `x!=3` error, newline and `;` tokens); rejection tests first; spec/lex re-written; goldens |
| 2  | render-revision  | Unicode render (underline core functions, prefix superscripts, subscripts, exponents, ligatures) and LaTeX output for the new syntax; round-trip proptest; spec/render and goldens; `docs/design.md` sections 2, 3, 8 and `docs/input.md` rewritten from `lang-choices.md`; README table and Life line; pending Life case in the new syntax |
| 3  | parser           | surface AST with spans: classes from tokens, right-to-left application, strands, exponents, axes, lambdas (`_l`/`_r`, named and `@` and `~` parameters), quotes, operand binding (F8/F9), `(expr)_` application, trains, guards, statements (`:=`, newlines, `;`), SC1 errors; deterministic grammar (at most one parse; boundary shapes rejected with specific errors, PRD F3); ambiguity corpus; `xetal parse` |
| 4  | canonical-fmt    | canonical fully parenthesized printer, `xetal fmt`, `parse(fmt(parse x)) == parse x` proptest |
| 5  | core-desugar     | Core IR with NodeId and spans; desugar currying, lambdas, named and lazy parameters, operand binding, trains, guards, statements; normalization-equivalence tests; `xetal core` |
| 6  | scalar-eval      | strict evaluator over Core: Int / Float / Bool scalars with T1-T3 and D-10 rules, symbols, bindings and shadowing (M1), closures, currying, guards, `~` call-by-need (E1-E4), mutable `!` variables (M2), L7 shadowing warnings, printed results (10a) for scalars; `xetal eval`, `xetal run`, `xetal FILE`; M1 demos as reg-rs goldens |
| 7  | m1-docs-release  | README tour for M0/M1 with every command a golden, docs sync, saga retrospective |

### Saga 2 retrospective

Delivered: the lexer and renderer rewritten to `lang-choices.md`, the
parser (`xetal parse`), the canonical formatter (`xetal fmt`), Core
desugaring (`xetal core`) and a strict scalar evaluator (`xetal eval`,
`xetal run`, `xetal FILE`), with the M1 demos in `demos/` and every
stage pinned by spec cases (lex, render, syntax, ambiguity, eval) and
reg-rs goldens.

What went well:

- Deciding the language one question at a time before coding paid off:
  steps 3-6 needed only two new decisions (train arity, TR4; the
  deterministic-grammar reading of PRD F3), both put to the user.
- Property tests caught real bugs early: touching underline runs in the
  inverse renderer (saga 1), and the formatter is checked to preserve
  both the tree and the Core.
- The spec harness with blessing plus review kept expectations honest
  and cheap to update when output changed on purpose.

What to do differently:

- A README rewrite in step 1 silently dropped the Status and
  Documentation sections; restored in step 3. Review whole-section
  replacements with a heading diff.
- A step commit missed `Cargo.lock`; stage it explicitly.
- A decision example was wrong (`0.1 + 0.2 = 0.3` needs parentheses
  under right-to-left evaluation); examples in `lang-choices.md`
  should be executed by tests, as user docs already are.
- sw-checklist limits (7 functions per module, 50 lines per function)
  forced several refactors after the fact; design modules to the limit
  up front.
- Deep recursion first crashed the test thread; the evaluator now runs
  on a large stack with a depth limit. Keep the no-panic rule in mind
  for every recursive component (parser and desugarer next).

## Saga 3 -- types-and-unit (M2)  [DONE, ARCHIVED]

Goal: static types (M2). `u:a_nswer := { @ -> 42 }; u:a_nswer @`
works and `u:a_nswer 42` is refused by the type checker before
anything runs.

| #  | Step slug        | Delivered                                                  |
| -- | ---------------- | ---------------------------------------------------------- |
| 1  | nesting-limit    | bracket nesting limit (64) and AST depth limit (256) with a `too-deep` error; deep-nesting property tests |
| 2  | type-core        | `xetal-types`: types, unifier with occurs check, `Num` and `Truthy` classes, schemes |
| 3  | infer            | Algorithm W over Core with Haskell-style numeric typing (T5), value restriction, late-bound module definitions, `f_loat` (B8) |
| 4  | type-cli         | `xetal type`; type-checked `eval`/`run` with `--untyped` (T6); binding groups; Float-literal elaboration; TYPE sections in the spec corpus; `demos/unit.xtl` and goldens |
| 5  | m2-docs-release  | README M2 tour (every command a golden), docs sync, this retrospective |

### Saga 3 retrospective

Delivered: Hindley-Milner inference with let-polymorphism and the
`Num`/`Truthy` classes, printed per item by `xetal type`; `xetal eval`
and `xetal run` refuse ill-typed programs, with `--untyped` for
experiments such as Y; the spec corpus carries TYPE sections; the
parser has explicit nesting limits.

What went well:

- Asking before resolving open typing rules (Haskell-style numbers,
  typed-by-default with `--untyped`) kept the implementation aligned
  with the user's intent; both went into `lang-choices.md` as T5/T6.
- Blessing TYPE sections across the whole corpus and reviewing the
  diff exposed two real bugs that unit tests had missed: mutually
  recursive definitions closing with unquantified variables, and a
  value printed as Int where its type was Float.

What to do differently:

- Type soundness needs whole-corpus checks, not only targeted unit
  tests: compare each case's TYPE with its RESULT (a Float type with
  an integral-looking result is a smell).
- Elaboration covers literals at monomorphic sites. A literal inside a
  polymorphic function returned unchanged into a Float context (for
  example `u:k_ := { @ -> 1 }` used where a Float is expected) still
  evaluates as Int; runtime arithmetic promotes, so only printing can
  differ. Closing this needs dictionary passing or specialization;
  revisit with the arrays saga's printer.
- The module-count limit (7 per crate) is full in `xetal-types`.
  Limits are met by expanding up and out, never by merging: a full
  module gets a sibling module, a full crate a sibling crate, a full
  component a sibling component. Saga 4 starts by moving to the
  components layout.

## Saga 4 -- arrays (M3)  [DONE, ARCHIVED]

`xetal-array`: dense row-major arrays, rank-0 scalars, strands, scalar
extension via one lifting rule, empty arrays, shape errors, 1-origin
(A5). Structural built-ins (B4, B5): `s_hape`, `r_eshape`, `r_ange`,
`o_ffsets`, `t_ally`, `f_irst`, `t_ake`, `d_rop`, `s_elect`, `r_avel`,
`c_at`. Division and equality rules (T2, T3), power (D-10). Strings as
Char vectors (section 13). Printed arrays (10a). Virtual ranges where
cheap. Property tests (shape of reshape). REPL (`xetal repl`).

| #  | Step slug           | Delivers                                                |
| -- | ------------------- | ------------------------------------------------------- |
| 1  | components-layout   | `components/<name>/` multi-crate workspaces (as in sw-mlpl), shared target dir, `scripts/build-all.sh`, per-component gate, `xetal-types` split into crates; no behavior change |
| 2  | num-dictionaries    | the Saga 3 polymorphic-literal gap closed by passing a hidden number type to `Num`-quantified functions |
| 3  | array-core          | dense arrays, strands, scalar extension, shape errors, printed arrays, Array types |
| 4  | identity-tacks      | `i_d`, `l_eft`, `r_ight` (B9); S and S' as hook, fork and lambdas |
| 5  | structural-builtins | B4/B5/B10 structural built-ins, 1-origin, property tests |
| 6  | concise-refactor    | built-in catalog (TOML + build.rs codegen), facade-only lib.rs, tests in files, reg-rs over test code; no behavior change |
| 7  | life-docs           | docs show only the tested Life line (golden `docs-life-line`) |
| 8  | strings             | Char comparisons (T8, `Eq`/`Ord`), string structure, Float printing per 10a |
| 9  | repl                | `xetal repl` (replaying session) |
| 10 | m3-docs-release     | README M3 tour, docs sync, this retrospective |

### Saga 4 retrospective

Delivered: dense 1-origin arrays with rank-erased types (T7), scalar
extension, strings as Char vectors with comparisons (T8), the
structural built-ins (B4, B5, B10), identity and the tacks (B9),
number-type dictionary passing (closing the Saga 3 gap), the REPL,
and a restructure into component workspaces with a generated
built-in catalog.

What went well:

- Asking before each open semantic question (array typing, fills,
  select order, `c_at` ranks, comparisons) kept every decision the
  user's; each is recorded in lang-choices and pinned by spec cases.
- Blessing and reviewing whole-corpus output again found real bugs:
  a quantified variable defaulted through an alias and through a
  structure (local polymorphism), fixed with unit tests.
- Data-driven code paid off at once: moving the built-ins into
  `builtins.toml` replaced four hand-kept lists, and making the type
  classes a table made `Eq` and `Ord` two rows.
- Goldens replaced 312 lines of assert_cmd tests with no loss of
  coverage.

What to do differently:

- Scripted text edits (Python replace with `count=1`) hit the wrong
  occurrence twice (a table and a spec expectation); check the diff of
  every scripted edit before building on it.
- Design new code to the stricter gates from the start: three
  functions or modules had to be split after sw-checklist failed.
- reg-rs reads a `--desc` starting with `--` as a flag; describe
  goldens in words.
- Known gaps: `e_xp` overflow prints `inf` (not valid input); a REPL
  session replays every accepted line, so its cost grows with the
  session (fine for interactive use). Replaying `r_oll!` is
  deterministic: a session keeps one seed (Saga 5).

## Saga 5 -- higher-order (M4)  [DONE, ARCHIVED]

Quoted functions and lambdas as values (F4), operand binding and
chaining (F8, F9) and applying function values (F5) already work for
user functions. This saga adds `r_/` (right fold) and `s_\` (prefix
reductions) on the leading axis with empty-reduce identities, `e_ach`
(dyadic by currying), `t_able`, `i_nner`, `c_ompose`, `s_wap`, and the
B7 search and random built-ins. Properties: reduce over concat, last
of scan equals reduce. Multi-axis reduce and scan (R1) move to Saga 6.

| #  | Step slug          | Delivers                                                  |
| -- | ------------------ | --------------------------------------------------------- |
| 1  | reduce-scan        | built-ins applying function values; `r_/`, `s_\`, identities |
| 2  | each-table         | `e_ach` (monadic and dyadic by currying), `t_able`         |
| 3  | inner-compose-swap | `i_nner`, `c_ompose`, `s_wap`                              |
| 4  | search-builtins    | `i_ndexOf` `m_ember?` `u_nique` `s_ort` `g_rade` `w_here`  |
| 5  | roll               | `r_oll!`, test-only seed, goldens tolerant of random output |
| 6  | hof-properties     | property tests                                            |
| 7  | m4-docs-release    | README M4 tour, docs sync, retrospective                  |

### Saga 5 retrospective

Delivered: `r_/` (right fold) and `s_\` (prefix reductions) with
typed empty identities, `e_ach` (dyadic by currying), `t_able`,
`i_nner`, `c_ompose`, `s_wap`, the search and order built-ins
(`i_ndexOf`, `m_ember?`, `u_nique`, `s_ort`, `g_rade`, `w_here`) and
`r_oll!`, in two new components (`hof`, `search`); a README M4 tour.

What went well:

- Asking the open semantic questions in two batches at planning time
  (fold direction, scan, dyadic each, identities, inner axes,
  randomness, sorting, where R1 belongs) let seven steps run without
  stopping, and every decision is the user's.
- One callback (`Caller`) let every higher-order built-in run any
  operand by the ordinary rules; `i_nner` reuses `r_/` through it
  instead of duplicating the fold and the identities.
- The elaborator, built for number dictionaries in Saga 4, carried
  typed identities with a small extension: an empty Float sum is
  `0.0` with nothing new in the evaluator.
- A mutation check showed the property tests catch a wrong one-pass
  scan at once; the shrunk case is kept as a regression seed.
- reg-rs `preprocess` pins random output by property (every roll in
  range) rather than by value, so goldens need no seed.

What to do differently:

- Expected spans and printed class contexts in new spec cases were
  guessed and often off by one; write `PLACEHOLDER` and review the
  blessed value instead of guessing.
- A one-pass scan is only safe where it is provably identical to the
  definition (exactly associative operands, Int sums that cannot
  overflow); Float `+` and `*` scans stay quadratic. Revisit with a
  compensated or blocked scheme if it matters.
- Known gaps: a point-free definition such as `u:s_um := r_/ '+` is
  monomorphic (value restriction, T5), so it is Int only; write
  `{ '+ r_/ _r }` for a polymorphic one. Dyadic `e_ach` over an empty
  array decides by the operand's visible arity. Monads can be written
  today with Church encodings (a Maybe with bind type-checks); a
  worked example fits the combinators saga.

## Saga 6 -- rotate-and-axes (M5)  [DONE, ARCHIVED]

`o_-` rotate (leading axis), `r_ev`, axis subscripts on any function
by the move-to-front rule (A6), multi-axis reduce and scan (R1),
multi-axis rotate giving every combination (A4). Axis validation.
Properties: rotate inverse. Animated 2-D rotate demo via CLI frames.
With these the Life one-liner runs (step 4 flips its acceptance
case to active); Saga 16 (life) adds the other Life goldens.

| #  | Step slug         | Delivers                                                   |
| -- | ----------------- | ---------------------------------------------------------- |
| 1  | rotate-reverse    | `o_-` (APL direction, amount lists as combinations), `r_ev` |
| 2  | axis-subscripts   | A6 move-to-front on any function, axis validation          |
| 3  | multi-axis        | `o_-_12` (A4), `r_/_12` and `s_\_12` (R1)                  |
| 4  | life-runs         | the Life acceptance case active                            |
| 5  | justfile          | `just` recipes over the scripts (inserted at user request) |
| 6  | rotate-properties | property tests                                             |
| 7  | rotate-demo       | animated 2-D rotate demo                                   |
| 8  | m5-docs-release   | README M5 tour, docs sync, retrospective                   |

### Saga 6 retrospective

Delivered: `o_-` and `r_ev`, axis subscripts on any function by the
move-to-front rule, rotate over several axes with every combination
of amounts, reduce and scan over several axes in turn; the Life
one-liner runs (a blinker demo with golden); a `justfile`; an
animated rotate demo.

What went well:

- Four open questions (rotate direction, amount lists, dyadic axes,
  moving the axis back) were settled with the user before the saga
  started, and the implementation followed them without surprises.
- The axis rule stayed general: the function's argument count comes
  from its type through the elaborator, the evaluator wraps the
  function as a built-in value, and one crate applies the rule; only
  rotate, reduce and scan define several axes, as A6 says.
- Life ran on the first try once the pieces existed, except for one
  real bug it exposed: the typed-identity wrapper hid `r_/` from the
  axis rule inside polymorphic functions. The fix is general (wrap
  the whole subscripted function), with a polymorphic test.

What to do differently:

- A mutation check first went unnoticed, because rotate handles its
  own axes and the properties exercised only rotate; model checks for
  rank-keeping functions under a subscript now catch it. Mutation-test
  each new rule, not just each new built-in.
- A pending acceptance case that starts passing has to flip in the
  same commit as the code, since the gate runs on every commit; plan
  that flip into the implementing step.
- Known gaps: `c_at_k` is refused (only the right argument's axis
  moves); `t_ally_2 M` and other rank-changing functions under a
  subscript are errors by design; the animation is a terminal
  playback of printed frames (no timing in the language).

## Saga 7 -- tui (M5b)  [DONE, ARCHIVED]

See the source as it is displayed while typing it as ASCII. A
front-end-agnostic view model (`components/view`) turns source, valid
or not, into styled segments: decorated Unicode glyphs (underlines,
subscript axes, superscript exponents and namespaces, APL alpha
and omega for `_l` / `_r`), a semantic class per token for highlighting, and a map
between raw byte offsets and rendered columns. Terminal widgets
(`components/tui`, ratatui + crossterm) draw it: an ASCII source
pane, a rendered pane, an output pane and an array viewer. Two apps
use them: `xetal edit FILE`, a nano-like editor with the ASCII text
on the left and the live rendered, highlighted view on the right,
types and diagnostics live below and results on Ctrl-R; and
`xetal repl`, which renders the line as it is typed when on a
terminal (piped input keeps the plain behavior). The view model and
widgets are the base for the stepping debugger (Saga 17) and the web
playground (Saga 10).

Decisions (with the user): live rendering in the REPL; split editor
with a live types/diagnostics pane and results on demand (effects such
as `p_rint!` and `r_oll!` run only on Ctrl-R); `_r` / `_l` render as
APL alpha and omega (first subscript l and r, changed at the
user's request: they read poorly); ratatui + crossterm, screens tested with TestBackend
buffer snapshots.

| #  | Step slug        | Delivers                                                    |
| -- | ---------------- | ----------------------------------------------------------- |
| 1  | lambda-glyphs    | compressed glyphs for `_r` `_l`, round-tripping            |
| 2  | view-model       | tolerant styled segments with classes and a span map; `xetal render --color` |
| 3  | tui-foundation   | text buffer, nano keymap, source and rendered panes, snapshots |
| 4  | editor           | `xetal edit FILE`: split panes, live types, Ctrl-R run, save |
| 5  | alpha-omega-glyphs | `_l` `_r` as APL alpha and omega (user request)           |
| 6  | operand-colors   | symbols light blue; a quote colored as its function (user request) |
| 7  | language-tour    | `demos/tour.xtl`: every feature, commented (user request)   |
| 8  | echo-run         | `xetal run --echo`: each statement, then its output (user request) |
| 9  | just-args        | `just run` / `just eval` pass flags through                 |
| 10 | diamond-glyph    | `;` as a black diamond (user request)                       |
| 11 | comment-rendering | comments keep their column; backquoted code drawn decorated |
| 12 | demo-fixes       | Life iterated, tour axes, `just install` (user request)     |
| 13 | macro-color      | macros bold yellow (user request)                           |
| 14 | array-view       | array viewer widget for results (reused by the debugger)    |
| 15 | repl-live        | live-rendered REPL line editor with history on a terminal   |
| 16 | tui-docs-release | README tour, debugger design notes, retrospective           |

### Saga 7 retrospective

Delivered: the view model (`components/view`: tolerant styled
segments with classes and a raw-to-rendered map, values as grids),
`xetal render --color` / `just pp`, the full-screen editor
`xetal edit` (split ASCII and decorated panes, live types, results as
grids on Ctrl-R, pane focus and scrolling, nano and Emacs keys), the
live-rendered REPL, notebook runs (`xetal run --echo` / `just show`),
a commented language tour (`demos/tour.xtl`), a `justfile` with
`install`, and Life iterated in its demo.

What went well:

- One view model behind every display meant each glyph or color
  decision (alpha and omega, the black diamond, operand colors, macros)
  was one table change that reached `pp`, `show`, the editor and the
  REPL at once.
- The editor and the line editor are state machines tested on
  ratatui's TestBackend and by key scripts; a pseudo-terminal smoke
  test checked the real terminal path (raw mode, events, restore).
- Reusing the REPL session gave notebook runs almost for free, with
  consistent rolls and no repeated printing.
- Most steps in this saga were the user's requests while using the
  tools; inserting them as saga steps kept the history honest.

What to do differently:

- Check what the user actually sees: glyphs that looked right in
  Unicode tables (subscript l, APL's diamond operator) were unreadable
  in the user's terminal font.
- Keep `target/release` current or say that it is not: the user hit a
  stale release binary; `just install` and the README now cover it.
- The user's uncommitted edit had to be set aside for several gates;
  ask sooner what to do with work in progress in the tree.
- Known gaps: the editor evaluates synchronously (a long run blocks
  the screen); the REPL line editor does not wrap lines longer than
  the terminal; screenshots of the editor are described, not shown.

## Saga 8 -- libraries (M6b)  [DONE, ARCHIVED]

The macro phase (MC1-MC9): `u_se<` with a required alias
(`"c:" u_se< "Combinators"`), libraries defining under `l:`, per-file
aliases with private imports, one shared instance per library, the
macro-phase error table. Library names display with their alias as a
superscript and in the library color (already in the view model); the
tour and `pp` / `show` / the editor cover a small library. Decided
with the user: in the pretty views `"c:" u_se< "Combinators"` draws
as superscript c and superscript equals (U+207C) in the library
color, then `u_se<` (u underlined, bold yellow), then the library name
in string color, so an import reads apart from a use such as `c:K_`. `xetal render`
keeps the exact tokens. Library names are capitalized by convention
(style guide). Scheduled before the combinators at the user's
request, so the birds are written once, directly as a library.

| #  | Step slug         | Delivers                                                   |
| -- | ----------------- | ---------------------------------------------------------- |
| 1  | sources           | multi-file source map; diagnostics name their file         |
| 2  | imports           | the macro phase: finding, validating, resolving, loading   |
| 3  | namespaces        | hidden namespaces, exports, private names, error rows      |
| 4  | first-library     | lib/Stats.xtl, a demo, the tour section, import display    |
| 5  | tools             | run / eval / echo / repl / edit expand imports             |
| 5  | readme-rewrite    | README as an overview, tours in docs/, images and video (user request) |
| 6  | org-babel         | xetal-mode, ob-xetal, the literate tour (user request)     |
| 7  | tools             | the REPL, notebooks, org sessions and the editor use libraries |
| 8  | libs-docs-release | M6b tour page, docs sync, retrospective                    |

### Saga 8 retrospective

Delivered: the macro phase (MC1-MC9) as a component of its own: a
multi-file source map, import finding and validation with every MC8
error row, library resolution (beside the file, XETAL_PATH, standard
libraries built in), hidden namespaces for exports and private names,
errors located in the file where they were written; `lib/Stats.xtl`;
every tool loading through `xetal-program`. Alongside, at the user's
request: the README rewritten as an overview with images and a tour
video, the milestone tours moved into docs/, Emacs support
(`xetal-mode`, `ob-xetal`) with a literate tour whose results are
checked, paced notebook runs, and plans for the web demo and for
porting the APL workspaces.

What went well:

- One combined text with a source map kept every later stage
  unchanged: the parser, checker and evaluator never learned about
  files.
- End-to-end tests through the checker and evaluator caught what unit
  tests would not have: a library name found the importer itself on a
  case-insensitive disk, and the mean of Stats was Int-only.
- Screenshots and recordings made by the tools themselves (vhs) found
  real display bugs (the ASCII pane dropping hidden text).

What to do differently:

- Anticipate rustfmt reflow and the checklist limits: several scripted
  edits missed reformatted text, and two modules had to be split after
  the fact; the user called this out, and the rule is now to design
  for the limits and edit formatted text.
- Look where tools are installed before saying they are missing
  (Emacs is an app, not on PATH).
- Known gaps: the REPL replays every accepted line with its libraries
  (fine interactively); `xetal core` and `xetal fmt` do not expand
  imports; a library cannot yet be run on its own (MC8 row 9 note).


## Saga 9 -- combinators (M6)  [DONE]

The birds I K S B C W V T and more, written with named parameters
(L4) in the first real library, `Combinators.xtl`, used as
`"c:" u_se< "Combinators"`, with inferred types checked by tests; Y
working through a lazy self parameter (E1-E3) and Z; user-written
control structures with lazy parameters. Function power (D-7):
`f_^3 x` and the built-in `n 'f_ p_ower x` (Life's generations become
`u:l_ife^4 board`). Combinator notebook demo (`demos/combinators.xtl`,
shown with `just show`). Monads with Church encodings: a Maybe
(`n_othing`, `j_ust`, `b_ind`) with safe division chained by bind,
type-checked, as spec cases and a demo (`demos/monads.xtl`); note what
needs nested arrays (the list monad's bind) or named types. The tour
gains a libraries section.

Decided with the user at planning: every bird Smullyan names that
type-checks goes in Combinators (the self-applying ones, M L U and the
textbook Y and Z, in an untyped demo); Y is in the library as a
recursive definition typed `(a -> a) -> a`; function power on any
function name, including a quoted operand; Maybe is a second standard
library.

| #  | Step slug            | Delivers                                                 |
| -- | -------------------- | -------------------------------------------------------- |
| 1  | aviary               | the birds, their spellings, `xetal type` of a library    |
| 2  | untyped-notebook     | notebook runs honor `--untyped`; every `just` recipe smoke-tested |
| 3  | power                | `f_^n` and `p_ower`                                      |
| 4  | combinators-library  | lib/Combinators.xtl, types pinned; untyped birds demo    |
| 5  | maybe                | lib/Maybe.xtl, demos/monads.xtl                          |
| 6  | editor-panes         | Ctrl-T zoom, Tab among views, strong current pane, visible cursor |
| 7  | tttml                | TTTML ported from sw-apl (demo for the user, same day)   |
| 8  | tttml-literate       | lib/TTTML.xtl (pure model), docs/literate/tttml.org; streaming one-pass notebooks in APL session layout |
| 9  | life-diagram         | `xetal diagram`, the README's annotated Life line        |
| 10 | combinator-diagrams  | six decoded combinator lines in docs/birds.md            |
| 11 | tttml-play           | quad names; files, keyboard, `f_ormat`, `n_umbers`; train-and-save and play demos |
| 12 | notebook             | tour Combinators section, literate birds.org, Life with power |
| 13 | idioms               | docs/idioms.md, X_eTaL beside mainstream and array languages |
| 14 | logo                 | the typeset logo (the README uses the user's modern logo) |
| 15 | keys-demo            | demos/keys.xtl, every input form beside what is typed    |
| 16 | keys-explicit        | explicit comments; axes shown default, explicit, other   |
| 17 | reference            | docs/reference.md, every built-in, generated and checked |
| 18 | raised-decimal       | decimal exponents raised, a middle dot as the point      |
| 19 | m6-docs-release      | M6 tour page, screenshots and video, docs sync, retrospective |

Retrospective. Planned as six steps, the saga ran to nineteen: all
thirteen additions came from the user while using what the earlier
steps built, and most were about seeing the language (diagrams, the
reference, idioms, the keys demo, the logo, the notebook layout)
rather than the language itself. That is the value of working in
view: TTTML, asked for as a same-day demo, forced files, the keyboard,
numbers as text and system names into the language well before their
planned saga, and exposed two real problems, both fixed: the notebook
replayed the whole file for every statement (a training program ran
its training again for each later line), and it showed nothing until
the end. Lessons: generate documentation from what runs (the reference
and the diagrams cannot drift, and generating the reference caught a
wrong example); expect display questions to recur, and answer them
with a rule rather than a special case (the raised decimal point);
and keep the gate honest about time (the smoke test, the literate
documents and the goldens now take about four minutes, most of it
running programs, where the evaluator's per-item operand calls are
the next speedup).

## Saga 10 -- web-playground (M9)

A live demo in the browser (Yew, compiled to WASM, deployed to GitHub
Pages under `pages/`) that is the terminal UI, not a new design: the
same editor (ASCII and decorated panes, the types/output pane, Tab
focus, nano and Emacs keys, Ctrl-R run, Ctrl-T zoom), the notebook
view of the language tour and a live-rendered REPL, drawn as a
monospace character grid with the same colors. It reuses the view
model, the grids, the text buffer and the keymap; the evaluator,
type checker and bundled libraries compile to WASM (the evaluator's
large-stack worker thread needs a single-threaded path there).
Decided with the user: the only parts that are not TUI are a Help
button (a dialog listing the keys and a short language summary) and
the footer the other live demos share (as in sw-mlpl): MIT License,
copyright, a GitHub repo-links dialog, Changes, Literate (the
exported literate tour), Blog, Discord, YouTube, Wiki, and build
info. Also decided with the user:
- The footer's Literate link leads to HTML exports of the literate
  documents (the tour, Life, and others as they are written), built
  into `./pages/literate/` with Org's HTML export.
- Built locally into `./pages` (committed) and published by a GitHub
  Actions workflow that deploys that folder (nothing is built on
  GitHub); the README links to it.
- A drop-down loads the canned `.xtl` files (the demos and the tour).
- Help opens a dialog explaining how the live editor works (moving the
  cursor, Tab between panes, Ctrl-T zoom, Ctrl-R run), dismissed by
  its corner X, a click on the background, or Escape.
- Load and save in the browser's local storage, like the workspaces
  of the sw-apl live demo (../../sw-vibe-coding/sw-apl).
- The standard libraries are bundled, the Combinators library among
  them, and the tour uses Combinators.
- Reprioritized by the user after Saga 9, to show the work in
  progress: the live demo comes before the ports. In the browser,
  `[]R_EAD` reads from a prompt and the files are kept in local
  storage.
Later: the stepping debugger's panes, "why this parse", hover
tooltips, a LaTeX view.

## Lane: classics (parallel to Saga 10, branch feat/classics) -- done

Asked for by the user: the classic APL example programs (Pascal's
triangle, the sieve, GCD, Hanoi, quicksort, inner-product graph
algorithms, finite differences, cellular automata, run-length
encoding, magic squares, Mastermind, Mandelbrot, Roman numerals, word
frequency, N-Queens, an APL subset interpreter, ...), one notebook
demo each in `demos/classics/`, a golden per demo, listed in the live
demo and indexed in `docs/classics.md`. Worked as a parallel lane
whose saga lives in `lanes/classics/.agentrail` (run agentrail with
`--saga lanes/classics`), so the main saga is untouched. The programs
are forcing functions: the ones that need them bring replicate
(B11), encode and decode (B12) and nested arrays (A7, static `Box a`,
printed boxed), decided with the user up front (D35-D37). Graphics came
next at the user's request (QD5, B13, D38-D39): pure SVG builders,
one `[]S_HOW` effect, frames animated, so Life, Queens, tic-tac-toe,
Mandelbrot and turtle drawings are pictures in the terminal's files,
the browser and a future desktop app (a webview host of the same
SVG). What each demo asked of the language (added, planned, and
friction kept for now) is tracked in `docs/dogfooding.md`; every step
that changes the language or the plan updates it.

| #  | Step slug                | Delivers |
| -- | ------------------------ | -------- |
Added at the user's request (an ADVANCEDEX note): IBM shipped a
workspace, ADVANCEDEX (saved 07/20/68), so APL\360 users could load,
run, change and trace real programs; the APL\360 User's Manual (1968,
and March 1970, GH20-0683-1, both at softwarepreservation.org) refers
to its Appendix B, Advanced Examples. The lane recovers those 32
functions with their sources, ports them (a historically grounded
curriculum rather than one compiled in hindsight), and sets about
twelve classics side by side across eras (APL\360, APL2, Dyalog,
X_eTaL) to show how array style evolved and what X_eTaL keeps or
changes. Follow-on outside this repo: a CLASSICS workspace in
sw-apl-workspaces holding the same programs as APL, by era. The
manual's advice to watch a subexpression through an output assignment
feeds the trace saga (Saga 17).

| 1  | classics-index           | docs/classics.md, conventions, Pascal's triangle |
| 2  | classics-broken-pipe     | a closed stdout ends a run quietly (found by the Pascal demo) |
| 3  | classics-trig            | `s_in` `c_os` `a_tan` `p_i` (B13) |
| 4  | classics-draw-grid       | `xetal-draw`, `[]G_RID`, `[]S_HOW`, animated Life (QD5) |
| 5  | classics-draw-path       | `[]P_ATH`, lib/Turtle.xtl, Sierpinski |
| 6  | classics-draw-raster     | large grids as images, palettes, Mandelbrot zoom and fly-over |
| 7  | classics-literate        | ob-xetal `:file` pictures, literate classics.org, animated SVG in the HTML export |
| 8  | classics-numbers         | sieve, primes, GCD, Fibonacci, factorial, Collatz |
| 9  | classics-draw-web        | a Draw pane in the live demo: done on main by the web lane (draw-pane) |
| 10 | classics-recursion       | Tower of Hanoi, quicksort |
| 11 | classics-graphs          | matrix product, transitive closure, Warshall, shortest paths |
| 12 | classics-sequences       | polynomials, moving average, differences, 1-D automaton |
| 13 | classics-data            | histogram, duplicates, sort and grade, run-length encoding |
| 14 | classics-puzzles         | magic square, Mastermind (Mandelbrot is in draw-raster) |
| 15 | classics-replicate       | `r_eplicate` (B11) |
| 16 | classics-encode-decode   | `e_ncode` / `d_ecode` (B12) |
| 17 | classics-radix-programs  | truth tables, base conversion, Roman numerals, RLE decode |
| 18 | classics-nested-design   | the remaining A7 questions, with the user |
| 19 | classics-nested-core     | `Box a`, nested values, string strands, `e_nclose`, `d_isclose`, DISPLAY printing (B16) |
| 20 | classics-nested-builtins | `p_artition`, `m_ap` (B14) |
| 21 | classics-nested-programs | word frequency, N-Queens drawn, ragged Pascal |
| 22 | classics-advancedex-source | IBM's ADVANCEDEX (1968): Appendix B of the APL\360 User's Manual transcribed and inventoried |
| 23 | classics-mini-apl        | an APL subset interpreter in X_eTaL |
| 24 | classics-release         | index, README link, retrospective, lane archived |
| -- | classics-advancedex-ports | backlog: ADVANCEDEX in X_eTaL, after the transcription (main saga, advancedex-transcribe) |
| -- | classics-eras            | backlog: twelve classics across eras: APL\360, APL2, Dyalog, X_eTaL |

Gaps found by the mini APL interpreter (classics-mini-apl), for later
decisions:
- No raze (APL's enlist): the boxes of a nested vector cannot be
  joined into one array, so the interpreter reads its number tokens
  one at a time instead of as one strand of text.
- `s_elect` takes no index from the end (APL's negative index is a
  rotate-and-take there): the last token is `(t_ally t) s_elect t`.
- No table of functions to dispatch on: the interpreter picks its
  function by a chain of guards on the name (a box of functions, or a
  `Map` from names, would say it once).
- No execute: the interpreter is the workaround, and it is also the
  test bed for one (`[]V_ALUE`, reserved in QD3).
- A comparison named at the top level is a Bool, not a number (seen
  again in the tokenizer, written `0 + ...`).

Retrospective (the lane is closed; its saga is archived in
`lanes/classics/.agentrail-archive/classics-20261001T201245/`):
- Delivered: thirty classic programs in `demos/classics/` (each a
  notebook with a golden, in the live demo and indexed in
  `docs/classics.md`), plus magmas and the first LeetCode demo;
  pictures (`[]G_RID`, `[]P_ATH`, `[]S_HOW`, raster images,
  animations); literate walkthroughs (classics, Hanoi three ways, the
  ducks two ways); a tiny APL interpreter with `)ORIGIN`.
- The programs worked as forcing functions: they brought trigonometry,
  replicate, encode and decode, catenate along an axis, nested arrays
  (`Box a`, string strands, enclose, disclose, partition, map, DISPLAY
  printing, `--ascii`), a quiet closed pipe and the ob-xetal picture
  results, each decided with the user and added test-first.
  `docs/dogfooding.md` keeps the full list, with the frictions the
  language keeps for now.
- What worked: one PR per step or two, branched from the newest main;
  decisions asked before building; the handoff file for what the
  cloud sandbox could not run (the wasm build, the live demo, the
  ADVANCEDEX sources).
- What to do differently: no stacked PRs (deleting a merged base
  branch closed the PR on top of it; each PR now branches from main);
  post a status well within ten minutes; a branch's stale reg-rs caches
  (`reg/*.tdb`) can fail another branch's goldens, so clear the ones
  without an `.rgt`.
- Backlog: the ADVANCEDEX ports (once main's advancedex-transcribe step
  has the sources) and the eras Rosetta, taken up by whichever lane
  has room; the gaps the interpreter found (above).

## Saga 43 -- a time-traveling debugger (prioritized by the user, 2026-11-04)

First, ahead of the steps in hand (166 discarded-value-lint, 174
terminal-math, which follow it): a debugger that steps through any program, X_eTaL-ML's
pipelines of equations in their expanded code included, showing every
intermediate value, with breakpoints, watches, the stack, 2D and 3D
views of arrays, stepping backward in time, and the Debug Adapter
Protocol for VS Code, Emacs and Neovim. The design is
docs/debugger-plan.md: one core (`xetal-debug`) over the steppable
evaluator (D50), checkpoints and replay for time travel (values are
immutable, so a checkpoint is cheap), expansions as sources of their
own, DAP first, then the terminal debugger and the live demo's page.
Steps 175-183: debug-core, debug-variables, debug-time-travel,
debug-expansion, debug-dap, debug-views, debug-tui, debug-web,
debug-ml. It supersedes Saga 17's stepper, whose trace tree it uses;
docs/debugger-plan.md section 9 has the decisions, made with the
user on 2026-11-05 (D189).

## Saga 44 -- editors (LSP, and X_eTaL in Emacs, JetBrains, VS Code and Zed)

After the debugger (Saga 43): `xetal lsp`, a language server built from
the checker, the linter and its fixes, completion, the `xetal doc`
model, the formatter and the renderer, beside `xetal dap`; then the
editors as clients of both: Emacs (eglot and dape), JetBrains (LSP4IJ,
in IntelliJ IDEA and RustRover), Zed (an extension in Rust) and VS Code
(the extension of Saga 43 gains the language server). The analysis and
the decisions (extensions first, no fork; a Code - OSS fork as Positron
did if a branded IDE is wanted later; MPS and the Eclipse IDE not used)
are docs/editors-plan.md. Steps 184-188: lsp-server, editor-emacs,
editor-jetbrains, editor-zed, editor-vscode-lsp.

## Next, in order (decided with the user, 2026-10-02; asks first, 2026-10-03)

Launch (the user, 2026-10-03): all six repositories are promoted on
Hacker News on Sunday morning. Reprioritized from docs/research4.txt
("stabilize, synchronize, explain, give people one obvious path"; no
new feature sagas before the launch). Must before it, in this order
(steps 043-063 of the agentrail saga):

1. The higher-order speed regression (Saga 30): guard, primitive
   operands, lean kernels, performance regression gates (elementwise,
   reduce, scan, each, table, inner, rotate, transpose, Life, a small
   matrix product; at most about 15% slower without the user's
   approval), release.
2. The promotion-blocker bugs: `--draw` ordering (E6), a bound
   condition in arithmetic, a `#!` program with `l:` names taken for a
   library, the empty Char array's DISPLAY kind (Saga 20), an error
   inside a library naming the calling line (E5); vendored provenance
   is fixed upstream (the asks ledger says how to use it).
3. The terminal's close-out (retrofit, release), so the games drop
   their replay workaround.

Moved before the launch (the user, 2026-10-04, when the launch moved
about a week out: features that make X_eTaL easier to use and
understand): readable type errors (Saga 27), `xetal doc` (Saga 32, a
rustdoc-style cross-reference), and the learn X_eTaL course (Saga 28),
in that order; the macros lane's Rust-like system macros (System.xtlm,
`i_nclude<`, `c_fg<`, `f_ile<`/`l_ine<`, `e_rror<`, `d_bg<`,
`a_ssert<`, `f_ormat<`, `p_anic<`) become a launch goal.

4. The front door: the core Pages site's landing page (TRY IT; LEARN,
   WATCH, ML, PLAY; EXTEND: libraries, macros, native extensions).
5. A concise beginner path (the full course follows the launch).
6. The status table, the README's ecosystem section, the docs sync.
7. The final cross-repository asks and status audit (the ledger).
8. Web-release: a version and a tag, a known-compatible snapshot.

In parallel, the macros lane (lanes/macros, a separate agent, one PR
per step): three system macros beside `u_se<` (`i_f<`, `u_nless<`,
`e_ach<`), then user `.xtlm` macro libraries and `xetal expand`, so
X_eTaL-libraries can ship Control.xtlm (the proof) and other
repositories' demos can use it. Strongly desirable but not blocking:
Test.xtlm, an ML network macro, the native typed host hook, readable
type errors. After the launch: everything else, in the order below.

The sibling repositories' asks come first (the user, 2026-10-03, after
X_eTaL-libraries reported none of its asks had landed). All of these
run as steps of the current agentrail saga (Saga 10's), before
web-release:

1. Saga 10 so far: demo-menu, advancedex-transcribe, int-strand-speed
   (ask D1), exponent-literals (ask D4), and the terminal (Saga 25) up
   to screen control (QD6).
2. Saga 30, the higher-order speed regression X_eTaL-demos found
   (`t_able`, `i_nner`), with X_eTaL-extensions' bug E6 (`--draw`
   before the subcommand) fixed right after its guard, then two bugs
   from the sibling repos: a bound condition in arithmetic
   (X_eTaL-demos) and a `#!` program with `l:` names taken for a
   library (X_eTaL-games).
3. Saga 19, macros (asks X1, X2, E2): `.xtlm` macro libraries, `u_se<`
   finding `Name.xtl` and `Name.xtlm`, long namespace prefixes,
   `Combinators.xtlm`.
4. Saga 20, array kinds (ask X5).
5. Steps of Saga 13 for asks X4 (`[]U_CS`, `[]A`, `[]D`) and E4 (a
   clock: `[]TS`, `[]D_L`); the rest of the quads later.
6. Saga 21, errors of one's own (ask X3), then ask E3 (the CLI usable
   as a library, for X_eTaL-extensions' xetal-x), then the sibling
   repos' feature asks that need decisions (mix, grade per row, amend,
   `[]G_RID` numbers with a typed color scale): decided with the user,
   then a step each. Decided already: `d_ecode` on any numbers (B18,
   ask X9), one small step in the radix component, wanted before
   X_eTaL-libraries' Polynomials library (macros and functions) ships;
   `e_ncode` stays Int-only.
7. The terminal's last steps (Saga 25: retrofit, release).
8. Saga 28, learn X_eTaL (a self-paced course, REPL and browser).
9. Saga 27, readable type errors, with ask E5 (an error in a library
   also names the program line that called it).
10. Saga 26, are we X_eTaL yet? (cleanup for a release), then
    web-release.
11. Then Saga 29 (algebraic data), Saga 31 (complex numbers, X_eTaL-demos'
    ask for Mandelbrot and Julia, on Saga 29's types), the rest of Saga 13, the retrofit
    saga, and Saga 11 and the rest as numbered: Saga 22 speed (ask D2,
    the speed lane), Saga 23 host bindings and native packages (asks
    D3, E1); the trace through `xetal-play` (ask D8) is a step of Saga
    17. The leetcode lane goes on in parallel (the classics, trains and
    transpose lanes are done and archived).

## Saga 45 -- the expression explorer (the user, 2026-11-24)

An interactive tool for exploring an X_eTaL expression, asked for by
the user after code_report's "Why I Love APL and Tacit Programming"
(its train trees at 5:40). It lives in this repository, as a new
component `components/explore`, not in a separate X_eTaL-tools
repository: it reads the internal crates (view, render, core, step,
debug) that change with each language step, so a change such as
TR5 or TR6 and its tree view land in one commit, pinned by the same
goldens, as `xetal edit`, `dap`, `doc` and `lint` are.

What it does:

- Typed as written (ASCII), shown as rendered (the view model, as
  `xetal edit` and the live demo do).
- Run again shortly after each edit (about 300 ms after typing stops),
  within a step budget, so a long loop cannot freeze it; the last
  good result stays shown beside a new error.
- Subexpressions and their partial results: hover or select a part
  of the expression to see its value (with type and shape, as the
  debugger's views draw it), or select a value to mark the
  expression that made it; the values come from the steppable
  evaluator through `xetal-debug` (Saga 43), mapped by span.
- A tree view, shown or hidden by a toggle: the expression as a tree,
  each node with its partial value; a train is drawn by its shape
  (fork, atop, hook, and TR5's constant and TR6's selfie and commute
  once they land), as Dyalog's and TinyAPL's train trees are.

Steps (after Saga 43's debug-core, which they build on):

1. explore-core: an expression's nodes with spans, values, types and
   shapes, one run within a budget, as data (no display).
2. explore-tree: the tree model, trains by shape, with its layout
   (an SVG through xetal-svg, text for the terminal).
3. explore-web: an Explore mode in the live demo: the debounced
   re-run, highlighting both ways, the tree toggle.
4. explore-tui: `xetal explore`, the same in the terminal on the
   editor's panes.

Progress: explore-core done (2026-12-02, the user: "can we make
progress on the expression explorer?"): `components/explore`, crate
`xetal-explore`, `explore(name, src, budget)`. Each node of Core
written in the program's own file (library code left out; a macro
call's expansion mapped back to the call) with its byte range, text
and parent; one run of the steppable evaluator a transition at a
time, a node's value being the first returned when the stack is back
at the depth it was evaluated at, so a function's body counts its
runs and keeps its first value; the output, the error (loading,
checking or running) and whether the run finished within its budget.
A value's type and shape are its own at run time; the checker's
static type per node, the subexpression's type before it runs, is
left for explore-tree, where it is shown.

explore-tree done (2026-12-02): crate `xetal-explore-tree`,
`tree(name, src, budget)`, `text(&tree)` and `svg(&tree)`. The tree
is built from the surface syntax, where trains keep their shape (Core
has desugared them, TR3): an application's function above its
arguments, a fork's middle element above the outer two (a hook when
the left one is `i_d`, B9), an atop's first above its second, a lambda
above its body's statements (also when it is a derived function's
operand, `'{ x -> x * 2 } e_ach`), a binding above its value, a guard
above its condition and result, a tuple above its parts. Each node
takes the value, run count and static type of the explorer's first
node written where it is (an application before the function it
applies); a train's node takes its middle (or first) element's, which
is the train applied. The static type is the checker's, per node
(`xetal_types::node_types`, recorded only when asked for, shown with
its classes: `Num a => a`). The text layout is an outline with the
value and the type in aligned columns; the SVG draws each statement's
tree top down. Goldens in the crate's tests/golden (`XETAL_BLESS=1`).
Left: a number literal inside a polymorphic function has no value
shown (elaboration replaces its node); a train of one element or with
a value on its left (TR6, TR5) is one node until they land.

explore-web done (2026-12-02): the live demo's Explore button opens
Explore mode on the file (component `webexplore`, crate
`xetal-webexplore`, `page_on` beside the debugger's). The text is typed
in ASCII in a box and drawn rendered under it; a key starts a 300 ms
wait that a later key cancels (a generation counter and a
`setTimeout`), then the text runs within 200000 steps. A run that fails
keeps the last good tree and its text, the error shown above them and
saying so; a first run that fails is shown as it is. A hover over a
rendered token marks the smallest node holding it
(`xetal_explore_tree::innermost`) and shows its text, static type,
first value and run count; a click selects it (again: none). The
values are a list (every node in order, indented by depth, its text
rendered; a click selects, a hover marks) or, with Tree, the tree's
SVG, whose node groups name their spans (`data-start`, `data-end`) so a
click maps to a node and a stylesheet marks the hovered and selected
ones. A hover maps to nodes only while the text is the one the shown
tree ran from. ui-check `explore` covers values, selection both ways,
the re-run, the error, the tree and Leave.

explore-tui done (2026-12-02): `xetal explore FILE`, component
`exploretui` (crate `xetal-exploretui`), a host-free state machine as
`xetal debug` is. The text is typed in the editor's panes (xetal-panes,
xetal-buffer: ASCII beside rendered); the cursor's expression is in
focus (the smallest node at the cursor or just before it), marked in
both panes and shown with its rendered text, static type, first value
and run count. Tab moves to the values, a list (each node's expression
rendered, indented by depth, its value in a column) or, with Ctrl-T,
the tree's text outline (`xetal_explore_tree::text`, a row per node in
the same order), where Up and Down choose a node and Enter goes to it
in the text. An edit marks the text stale; the terminal loop runs it
again when no key comes for 300 ms (`event::poll`), and `--screen`
settles once after its keys. Keeping the last good tree beside an error
moved into `xetal-explore-tree` (`Kept`, `BUDGET`), which the live
demo's page uses too. The CLI's terminal commands (edit, debug,
explore) moved to xetal-cli's terminal.rs. Goldens:
reg/explore-screen-{start,values,tree,error,edit,goto,quit}; the user
page is docs/exploring.md. Saga 45's four steps are done.

The live demo comes first: it reaches the videos' audience, and the
videos can record it (the planned `t-trains` episode animates trains
with its tree view).

## Saga 46 -- the desktop app (the user, 2026-11-25)

The live demo as a desktop application: its own window, no browser
tab, the same Yew page (rendered as you type, types, Run, the
terminal, the notebook), and the computer's own files in place of the
browser's storage. Rust only (no Node, as every page here): `wry` (the
system's web view: WebKit on macOS and Linux, WebView2 on Windows) and
`tao` for the window, not Tauri's CLI, in a new component
`components/desktop` with its own binary, `xetal-desktop [FILE]`, so
the CLI stays small. The page is the live demo's `dist`, built by
trunk and served to the web view from the binary itself through a
custom protocol (nothing on the network).

Steps (at the end of the queue, the user kept the order):

1. desktop-shell: the window showing the embedded live demo, its run
   worker working under the custom protocol (the first risk to settle:
   a worker's script must come from the page's own origin), the
   window's title and size remembered; a headless smoke test.
2. desktop-files: Open and Save on the disk (a native dialog, through
   the web view's IPC to Rust), `xetal-desktop FILE` opening a file,
   reloading when it changes on disk, libraries and data files beside
   it found as the CLI finds them (QD9).
3. desktop-release: a macOS app bundle and a Linux binary (signing
   noted, not done), `just desktop`, docs/desktop.md, the README.

## Saga 47 -- library development in the live demo (the user, 2026-11-28)

A view of the live demo for writing a library and trying it at once,
five panes in two resizable rows:

- the library: its name (`Name`) and its definition, a macro library
  (`Name.xtlm`) or a library of functions (`Name.xtl`), as typed on
  the left and rendered on the right;
- the program using it: `"n:" u_se< "Name"` and calls of its macros
  and functions, as typed on the left and rendered on the right;
- below both, the types while editing, and after Run the output as a
  notebook (Boxed as the toolbar sets it).

The library is written to the browser's store under its name as it is
typed, so the program's `u_se<` finds it with no save; an edit in
either pane checks the program again, an error in the library is
shown in the library's pane at its line (not at the program's
`u_se<`), and `xetal expand`'s text of the program is one tab of the
bottom pane, which is where a macro's output is read. Both texts are
saved and opened together (a pair: the library and its trial
program), and the standard and collection libraries open in it as
starting points (copied, never edited in place).

Steps (next after step 182, the debugger page; moved up by the user, 2026-11-28):

1. libdev-layout: the view (a toolbar mode beside Terminal), its five
   panes and two resizable splits (xetal-layout), the library's name
   and kind; a crate of its own, not xetal-web (expand up and out).
2. libdev-live: the library in the store as typed, the program checked
   again on either edit, the library's errors placed in its pane, the
   expansion tab, the notebook and Boxed output.
3. libdev-release: Open and Save of pairs, the libraries as starting
   points, Help, a nightly UI check (a macro typed, used, its expansion
   and output read), docs and the README.

## Saga 30 -- the higher-order speed regression (soon)

X_eTaL-demos found it re-vendoring from 06d39fa to abb8274 (their
docs/xetal-asks.md, 2026-10-03): `t_able` became about 2.7x slower and
`i_nner` about 1.5x (their nbody, image-pipeline and ternary-net pages
1.7 to 2.2x), while elementwise arithmetic got about 8x faster. The
cause is step 037 (cd80454): the higher-order built-ins became kernels
built from combinators, so every element allocates boxed closures and
goes through several dynamic calls and the machine, where before it
was one callback in a Rust loop. Taken right after the terminal's
screen-control step. Overlaps the speed lane's planned operand kernels
(Saga 22 step 3), which then builds on this.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | hof-guard | A deterministic guard: the machine transitions a `t_able`, `i_nner`, `e_ach`, reduce or scan takes, counted in tests (a primitive operand must cost no machine work per element; a lambda a fixed small number of transitions per call); the demos' repro programs in `bench/`. |
| 2 | prim-operands | A first-order built-in operand (`'*`, `'+`, `'r_ight`, or partly applied) runs no user code, so nothing can pause: the higher-order built-in computes directly (outer product, matrix product, folds) without the machine - past 06d39fa's speed. |
| 3 | lean-kernels | For user-function operands, `e_ach`, `m_ap`, `t_able`, `i_nner`, reduce and scan as hand-written index state machines, not nested combinators: nothing allocated per element; back to (or past) 06d39fa. Measured case from the Rosetta stone's profiling (Saga 34 step 14, docs/speed.md): `v:e_scape` as `j_oin 'e_sc m_ap t` cost about 8 us a character (a lambda call through the machine, a box, then a reduce with a lambda over boxed texts, quadratic in copies), 180 us for a 23-character attribute value; the frame's remaining 6 ms of faces is this cost. The targets: a lambda operand under 1 us a call, and a join of boxed texts that copies each once. |
| 4 | regression-release | The numbers before and after in `docs/speed.md`, CHANGES, and X_eTaL-demos told it can re-vendor. |

## Saga 31 -- complex numbers

Asked for by X_eTaL-demos (Mandelbrot and Julia, which carry two
Float planes today); deferred in lang-choices section 15 ("via the
type-extension mechanism"), now placed after Saga 29 (algebraic data),
whose types it can build on. Decisions with the user first: the
literal (`3j4` is reserved and a lex error today), a Complex type in
the Num class or beside it, printing, the built-ins that extend
(arithmetic, `a_bs`, `e_xp`, `l_og`, a conjugate, real and imaginary
parts), equality, and arrays of Complex. Then the type, the
arithmetic, the demos' rewrite (the retrofit), and the release.

## Saga 25 -- the terminal (browser and CLI)

Asked for by the user and by X_eTaL-games: interactive programs
(anything that reads with `[]R_EAD`) get a real terminal in the live
demo instead of `window.prompt` dialogs, and text-UI programs get screen
control. It is a CLI emulated in the page with Rust, Yew and WASM, as
`../../sw-embed/web-sw-tos` does; nothing else is involved. What is
taken from web-sw-tos (its docs/architecture.md):

- A character grid (cells with a character, foreground, background,
  bold) owned by plain Rust and drawn by Yew, with scrollback.
- Keys from the window, not a focused element (its `src/browser.rs`
  `on_keydown`: Meta and Alt left to the browser); key translation a
  pure, tested function (its `crates/swtos-input/src/translate.rs`).
- The program stepped by the page in ticks within a time budget (its
  `crates/swtos-session/src/driver.rs` `run`), never blocking: a program
  waiting for a line simply does not advance until Enter.
- The browser touched in one module only; time injected through a
  trait; the session logic tested natively; dependencies one way.

Decided with the user (2026-10-02): a steppable evaluator, as
web-sw-tos steps its emulator. web-sw-tos never blocks because its
program's state is data (the emulated CPU's registers and memory): the
page runs a batch per tick and a program waiting for a key is simply
not advancing. X_eTaL's evaluator keeps a running program's state on
the Rust call stack, so it cannot stop inside `[]R_EAD` and continue
later; it becomes an explicit machine (the expression being evaluated,
pending applications and environments as data, the higher-order
built-ins as steps rather than callbacks), run in slices, waiting at
`[]R_EAD` (or a key) until a line arrives. One evaluator serves the
CLI and the page. Rejected: re-running the program on each line
(nonsensical for a stateful loop such as a text adventure) and a worker
sleeping on `Atomics.wait` (needs cross-origin isolation, which GitHub
Pages cannot give without a non-Rust service worker). Screen
control is named quads (QD6), applied to the grid in the page and
written as ANSI by the CLI.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | terminal-decisions | Done: the steppable evaluator (above); the quads' names, key codes and palette are settled at screen-control. |
| 2 | steppable-core | The core evaluator as an explicit machine over a heap stack, run in slices with a budget; every spec case and golden unchanged. |
| 3 | steppable-hof | The higher-order built-ins that call user functions become steps of the machine, not callbacks. |
| 4 | resumable-run | A run returns a waiting state at `[]R_EAD` (or a key) and resumes with the line; tested natively, the CLI unchanged. |
| 5 | terminal-grid | Crates on the web-sw-tos split: the grid (cells, attributes, scrollback, line editing with echo, backspace and history), key translation, and the session that feeds lines to the waiting run; all pure Rust, tested natively. |
| 6 | terminal-pane | The live demo's output pane becomes the terminal (Yew, keys from the window); `[]R_EAD` reads from it; no `window.prompt` left. Checked in headless Chrome. |
| 7 | screen-control | The quads (QD6): write at a row and column, clear, style, one key, the terminal's facts, standard error in red; the same in the grid and as ANSI at the CLI. |
| 8 | terminal-retrofit | Done: TTTML play and Mastermind ran in the pane since terminal-pane; now they draw in color where the terminal says it can (`[]T_E`'s fourth fact: a terminal, the pane), Mastermind's pegs and verdict, TTTML's verdict, and stay plain when piped, so no golden moved (tests/terminal_colors.rs in xetal-play checks the colored path). |
| 9 | terminal-release | Done: docs/terminal.md (reading, drawing, and `xetal_play::Interactive` for a page of one's own), the README links it, Help names `[]K_EY` and the drawing calls; X_eTaL-games' ask G1 landed, and its pane-as-a-crate ask (G23) planned as a step of its own. |

### Saga 25 retrospective

The hard part was the first: a run that stops where it reads and goes
on later meant an explicit machine in place of the Rust call stack
(steppable-core, steppable-hof), and that machine later carried more
than the terminal: events and the real-time games, the notebook in
the browser, and the time-traveling debugger's checkpoints (Saga 43),
which copy its state as a value. The grid and the pane were short
once the run could wait. What lagged was the telling: the run landed
in October and the games built their click-driven pages on it, but
their typed games still replayed the whole session on every line
until the release said how to use it; a run a sibling can use should
be announced in its ask's row the day it lands, not at the saga's end.
The pane itself is still part of the live demo; a page outside it
writes its own (G23).

## Decided: `a_ssert<` stops, `c_heck<` reports (MC34)

Raised by the user 2026-10-17 while naming the shape check and decided
2026-11-17: the reporting macro of MC27 is renamed `c_heck<`, and
`a_ssert<` stops as Rust's `assert!` does. Step 198 (assert-check)
does it, with `xetal migrate` rewriting old uses to `c_heck<`. A survey
the same day: X_eTaL-games has 68 uses in the 21 scripted games, each a
block "What the game guarantees" at the end of the script, relying on
the line on standard error to fail its tests (`c_heck<` after the
migration; `a_ssert<` would fit their intent, as a broken guarantee
makes the rest of the script meaningless); X_eTaL-libraries and
X_eTaL-gpu name it in their docs only; the other siblings do not use
it; here, demos/macros.xtl and lib/System.xtlm.

## Planned: a `Never` type (T11)

Asked for by the user 2026-11-17, inspired by Rust's `!`: the type of
what never gives a value, inferred. Step 199 (never-type).

## Saga 27 -- readable type errors

Asked for by the user (2026-10-03): a type error says only `expected
Int, found Float at 29..42`, a byte range with no line, no source, no
reason and no hint (trains alone got explanatory notes, D46 and D47).
After the terminal and macros (expansions need errors that point at
the right place) and before the release cleanup (Saga 26), so the
release shows readable errors and its docs step covers them.

Noted by the blog's agent (2026-10-17), to be taken up by steps 1 and
2: today the place is written two ways. A one-file program gets a byte
range (`expected a number, found Char at 16..23`); a program that
imports anything (so there is more than one file) gets
`FILE:LINE:COLUMN` from `xetal_sources::describe`, which is why an
error in macro-generated code, always inside a program with an import,
shows a file and line while the same error in plain code shows none.
Step 1 makes the located form the only one. The mismatch message
(`expected Int, found Float`) also does not say which operand is the
whole number; step 2's origins do.

Done in the readable lane (lanes/readable, D164-D168): all five steps,
with ask E5 (an error in a library names the program's call).

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | located | Every diagnostic shown with its file, line and column and the source line with the spot underlined (in the drawn form where the output is drawn), in the CLI, the REPL, the editor and the live demo; goldens rebased on purpose. |
| 2 | explained | A type mismatch says where each side's type came from: a binding (`n := 3` on line 1 is Int), a literal, a built-in's signature (`/` always gives a Float), a lambda's parameter as used; the checker records the origin of each type variable's binding. |
| 3 | hints | Hints for the common cases: `f_loat` for Int against Float (B8), `e_nclose` and `d_isclose` for a Box, an argument missing or one too many, a function where a value is expected (a quote missing, F4), a `!` variable assigned without `!`. |
| 4 | type-errors-doc | `docs/literate/type-errors.org`: each common mistake as a short wrong program, its error as recorded, and the fix, published with the other literate documents and linked from the tour and Help; goldens for each. |
| 5 | errors-release | README, reference (the error codes), design register, CHANGES, pages. |

## Saga 26 -- are we X_eTaL yet? (cleanup for a release)

Asked for by the user (2026-10-03), from the release review in
docs/research3.txt: the implementation has moved faster than the
product story, the documentation and the sibling repositories, so a
reader cannot tell what works today. This repository's part only (the
siblings clean up their own). It comes after the terminal (Saga 25)
and macros (Saga 19) and before web-release, which becomes the
release.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | status-table | `docs/status.md`, "what works today": every feature with its state (works, partial, planned), generated from the built-in catalog, the spec cases and the decisions marked "not yet implemented", and checked current by the gate; the README's Status points to it, so `plan.md` is never needed to learn whether something exists. |
| 2 | plan-audit | `plan.md` in three plain parts: done (each saga one line, its retrospective linked), active, and future or research; lang-choices' "not yet implemented" markers made true; stale cross-cutting entries removed. |
| 3 | docs-sync | README, tour, reference, syntax poster, literate documents, Help and the live demo's menus reconciled with what exists (trains, transpose, exponents, the terminal, macros, `xetal expand`); every example executed by a spec case or golden. |
| 4 | ecosystem | The README's half-page ecosystem section: the value proposition (APL's whole-array model with Haskell's inferred types and composition and Rust's explicit, robust interfaces), Extensible in three layers ("libraries extend the vocabulary; macros extend the language; native extensions extend the machine"), why static typing makes that extensibility safe (library interfaces typed, macro expansions checked, native facades typed), and the repositories (X_eTaL, -demos, -ML, -games, -libraries, -extensions), each with one line and a link; one ecosystem diagram (an image, the README staying ASCII) and a "start here" page. |
| 5 | asks-ledger | `docs/asks.md`: every ask the sibling repositories filed, with its state in this repository (landed with the commit, planned with the saga, declined with the reason), checked by running each repro against this build (a script here; the siblings update their own files). |
| 6 | fresh-user | An automated walkthrough as a stranger would take it: a clean clone, build, `just tour`, a hello program, an array program, a library import, a `.xtlm` import, `xetal expand`, the live demo with an interactive program; in the gate or a `just` recipe. |
| 7 | release-candidate | The walkthrough by hand, a release checklist (the four gates of research3: language, tooling, proof, presentation; `just bench-check` within 15% of the baseline), CHANGES summarized, a version and a release tag, the pages published. |

## Saga 20 -- array kinds (empty arrays remember their kind)

Asked for by X_eTaL-libraries (ask X5): `d_isplay ""` draws the
numbers mark `~`, because at run time an empty array has no items to
say what kind it is, and `""` and `0 r_eshape 1` are the same value.
Decision T9 (made with the user): an array keeps the kind of its items,
as APL2's prototype does.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | kind-in-arrays | Failing tests first (`d_isplay ""`, an empty piece of a split, `0 t_ake "abc"`, boxes); the array (or the evaluator's array value) carries an item kind; literals and `""` set it. |
| 2 | kind-through-primitives | Every primitive that can make an empty array keeps its argument's kind (reshape, take, drop, compress, replicate, partition, where, each, catenate of empties, outer products); a test per primitive. |
| 3 | kind-shown | DISPLAY, Boxed output and the live demo mark empty arrays by kind; goldens rebased on purpose; reference and design register. |

## Saga 29 -- algebraic data (tuples, records, enums, matching)

Retired (the user, 2026-11-28, TU13, D213): X_eTaL's types stay
scalars, arrays and tuples; no records, sums, recursive or
user-declared types. Tuples landed in Saga 39; the steps below are not
done and will not be. What follows is the saga as it was planned.

Under review (2026-10-10, lanes/adt step 1): the user does not want
records, sums and matching in the ML style. `docs/adt.md` proposes
instead, array first and with as little new language as possible: an
accessor macro over tuples, a style rule for when a tuple is justified
(an array and named positions, a tuple and accessors, columns), and
perhaps one small feature, a tag type, for type identity and
enumerations. Its questions are open; the steps below stand until the
user decides, then are replaced.

Replanned on Saga 39's types (2026-10-10): tuples landed there
(TU1-TU12, D121-D134): a product type `(a, b)` in the checker, a Core
`Tuple` form with `Proj`, patterns in bindings and parameters, boxed
tuples as array items, `Any a` for variables that may be tuples. This
saga now builds records and sums on those types; the rest of this
introduction is its original motivation.

Asked for by the user (2026-10-03): X_eTaL has no typed tuples,
records or sum types. Every array, nested ones too, has one element
type (`Box a`, B14), so a pair of an Int and a text, or a game state
of an Int count and a Float grid (X_eTaL-demos' ask D7), cannot be
written; and choices are spelled as strings, which the user rejects
as a code smell in a typed language. The terminal's `Color` and `Key`
(QD6) are the first built-in enums, made general so this saga absorbs
them. Placed before errors (Saga 21), whose errors can then be typed
values. The design is decided with the user first.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | adt-decisions | With the user, on Saga 39's tuples: records as named tuples (TU12 kept `(w: 1, k: 0)` free: a record literal is a tuple whose parts are named, its type `(w: Float, k: Int)`, the record-field error then retired); field access (a pattern by name, `(w: w, k: _) := r`, and/or a projection by name lowered to `Proj`); functional update; whether a record type is declared (nominal) or structural like tuples; sum types (constructors, their decoration and class: a constructor is a function, a nullary one a value; enums the simplest), matching (guards extended with patterns, exhaustiveness checked from the declaration), printing, polymorphic sums (`Maybe a`, `Result a e`), sums as boxed array items as TU8 does for tuples, and how `Color` and `Key` become ordinary declarations. |
| 2 | tuples | Done in Saga 39 (lanes/tuples, PRs #106-#115). |
| 3 | records | Named tuples: the literal, the type, access by name (pattern and projection, both desugared to Saga 39's `Proj`), functional update; X_eTaL-demos' game states (D7) and the Rosetta stone's `(axes, pointer, clock)` (D134) as the test cases, their parts then named. |
| 4 | sums | Sum types and enums: declarations, constructors, matching as patterns in guards with exhaustiveness; `Maybe a` and `Result a e` as library types; a sum's payload may be a tuple or record. |
| 5 | adt-builtins | `Color` and `Key` re-expressed as ordinary enums in the Terminal library (their constructor functions retired); the Combinators library's Church-encoded maybe (CB3) beside a real one. |
| 6 | adt-retrofit | Programs that choose by strings rewritten (cm:m_ode's "touring"/"holding"/"paused" first), tuple states whose parts read better named moved to records; goldens rebased on purpose. |
| 7 | adt-release | README tour, reference, design register, CHANGES, pages. |

## Saga 21 -- errors of one's own (raise, catch, retry, continue)

Asked for by X_eTaL-libraries (ask X3) and on the wish list (error
handling, tests in XeTaL): a program cannot stop with an error it
chooses, nor recover from one (a failing `[]N_GET`). Decided with the
user (2026-10-04; lang-choices ER1-ER4): `[]S_IGNAL` raises an error
of one's own; a typed built-in runs a protected body and, on an error,
a handler whose outcome is recover (a value of the body's type), retry,
halt or a typed continue (for errors raised resumably), with a cleanup
that always runs; `t_ry<`, `c_atch<`, `f_inally<` and the handler's
`r_ecover<`, `r_etry<`, `h_alt<`, `c_ontinue<` are System.xtlm macros
over those built-ins. Run as lanes/errors (one PR per step).

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | signal | `[]S_IGNAL`: an error of one's own, reported as any error, a non-zero exit status uncaught; `[]P_ANIC` as a signal; spec cases and goldens. |
| 2 | trap | The trap built-in: a protected body, codes to catch, a handler given an `Error` (code, message, place, read by quads) choosing recover, retry or halt, a cleanup always run; the step evaluator unwinds to it; `[]N_GET` of a missing file as the first case. Names settled with the user. |
| 3 | continue | The typed continue (ER3): the resumable form of a signal, designed with the user, and resuming at the point of error. |
| 4 | try-macros | System.xtlm: `t_ry<`, `c_atch<`, `f_inally<`, `r_ecover<`, `r_etry<`, `h_alt<`, `c_ontinue<`, with doc comments and examples (run by `xetal doc --test`). |
| 5 | errors-retrofit | Check's text-report workaround and other workarounds rewritten; goldens rebased on purpose. |
| 6 | errors-release | README tour, reference, literate section, CHANGES, pages. |

## Saga 33 -- unit tests (`xetal test`, assertions, xetalunit)

Asked for by the user (2026-10-04), after sw-MLPL's mlplunit: unit
testing of X_eTaL programs and libraries in the manner of JUnit 4 and
TestNG. Decided with the user: tests are definitions of `@` tagged
`## @test` in a `tests/` directory (S11: `@expect error[code]`,
`@skip`, `@tag name`; any other `@word` is an error); `xetal test`
finds and runs them, each in its own session (the doc tests'
machinery), reporting as `cargo test` does (and JUnit XML for CI),
with a non-zero exit status on a failure; Check is split: its
assertions become a standard library here (usable by X_eTaL's own
tests and doc tests), and xetalunit, a separate library in
X_eTaL-libraries, builds fixtures, parameterized cases and reports on
them. After Saga 21, so `@expect` and xetalunit can use catching.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | test-tags | S11: `## @` tags in the doc model, unknown tags an error (`xetal doc` reports them too). |
| 2 | xetal-test | `xetal test [FILE or DIR]`: `tests/` found, each test one session, `@expect` matched, report, JUnit XML, exit status; goldens; the gate runs this repository's tests. |
| 3 | assertions | The assertion standard library (from Check's `i_s`, `n_ear`, ...), with doc examples; X_eTaL-libraries' Check rebased on it. |
| 4 | xetalunit | In X_eTaL-libraries (that repository's PR): fixtures, parameterized cases and reports on the assertions and `xetal test`. |
| 5 | tests-everywhere | `tests/` and `just test` in each sibling repository, through each one's own process. |

## Saga 34 -- rosetta (the idioms compared, on an impossible stone) (done)

Done 2026-10-06 (lanes/rosetta, PRs #80 to #95; D92 to D106; the
literate document docs/literate/rosetta.org). The user's idea (2026-10-05, from docs/research5.txt; the design is
docs/rosetta.md): a live demo that compares how languages write the
same idiom as a split rotating stone. Rolling the stone up and down
changes the idiom, turning the top half the language shown, turning
the bottom half the language compared with; unattended it tumbles
through `for idiom, for top, for bottom`, dwelling long enough to read.
The demo is an X_eTaL program (state machine, projection, SVG scene);
Rust is its shell (events, the picture pane, the TOML reader). The
data is one `data.toml` read as aligned arrays over the idiom and
language axes (not records), which also generates `docs/idioms.md`.
The acceptance test of the architecture: `xetal run` with a scripted
event queue writes the same frames the browser shows. Run as
lanes/rosetta (one PR per step from the latest main); decisions with
the user at step 1 before anything is built; the cube steps come
before the stone and are the review point.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | rosetta-decisions | With the user: the event built-in (`[]E_VENT` and its readers, the CLI's scripted queue), the table built-in (`[]T_ABLE file name`, strings only), the TOML schema (axes, then `names`, `input`, `source`, `output`, `notes`), the first idiom and language lists; recorded in lang-choices (RS1..) and design.md. |
| 2 | geometry-lib | `lib/Geometry3D.xtl`: rotations about three axes, a perspective projection, depth order of faces; tests on known rotations; doc examples. |
| 3 | svg-lib | `lib/Svg.xtl`: scene values (polygon, path, text, group, clip, transform, gradient) and their SVG text; `[]S_HOW` of a scene; tests. |
| 4 | cube | A rotating wireframe, then solid, cube from the two libraries, animated with the clock: frames to files from the CLI, the pane in the browser. The review point: if the cube is not elegant X_eTaL, the plan changes here. |
| 5 | events | `[]E_VENT` and readers in the catalog; `xetal run --events FILE` (a scripted queue; the CLI acceptance test); the browser's pointer and clock bridge in the worker; spec cases and goldens. |
| 6 | table | `[]T_ABLE`: the Rust TOML loader, aligned arrays, missing cells empty; `demos/rosetta/data.toml` with the array languages' idioms; `just rosetta-check` (every cell named, every X_eTaL cell runs). |
| 7 | split-face | The impossible geometry: a vertical carousel of idioms and two horizontal carousels of languages, clipped to the halves; one static comparison (Rotate: X_eTaL vs K) from the data. |
| 8 | axes | `comparison.xtl`: one Axis abstraction (items, enabled, current, angle, target, advance, retreat, snap, select) for the idiom, top and bottom axes; indexes are the truth; transition tests from the CLI with scripted events. |
| 9 | pointer | Drag a half sideways, drag anywhere up and down, click to pause a half, inertia and snapping to the nearest face, the short-way turn on a selection that leaves the half paused. |
| 10 | attract | The nested traversal with dwell points, the overlapped tumble, pause on interaction and resume after idle; the velocities as data. |
| 11 | faces | Faces: name, source, output; X_eTaL colored by xetal-view, other languages by classified spans from the data; the missing-implementation face. |
| 12 | web-host | `pages/rosetta/`: the Yew page with the idiom list, the two-level language lists, URL state, keyboard, `prefers-reduced-motion`; the worker runs the program; the catalog links it. |
| 13 | idioms-doc | `docs/idioms.md` generated from `data.toml` (`just idioms`), checked by the gate; the X_eTaL column still run by the idioms spec case. |
| 14 | profile | Frame time in the worker and from the CLI against the budget (30 frames a second, about 60 shapes); what the interpreter needs goes to Saga 30's follow-up, and only a measured shortfall moves work into Rust. |
| 15 | rosetta-release | `docs/literate/rosetta.org`, screenshots in the visual regression, README and catalog links, the frictions in dogfooding.md, CHANGES, pages; the lane archived. |

## Saga 35 -- rosetta-languages (more languages, sets, the microscope)

After Saga 34 (docs/rosetta.md, M2): the mainstream languages of
docs/idioms.md and then C++, FORTH, Go, Haskell, Kotlin and Scala, as
data grouped into families (the acceptance test: no program file
changes); language sets per half and idiom sets (membership by check
box, selection by radio button; attract mode walks the enabled ones;
the halves may differ in face count); diagonal drags (dx the half's
language, dy the idiom); the microscope view (the matrix beside the
stone with the two cursors). A desktop host in X_eTaL-extensions
(the same program, a native window) is planned in that repository.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | mainstream-data | The mainstream languages' cells, families in the data, classified spans; the stone unchanged. |
| 2 | language-sets | Presets and custom membership per half, idiom sets; attract over the enabled; URL state for sets. |
| 3 | diagonal-drag | Both axes from one drag of a half. |
| 4 | microscope | The matrix view with the cursors. |
| 5 | languages-release | Docs, screenshots, CHANGES, pages. |

## Saga 36 -- labeled axes (an experiment, from Rosetta's data)

After Saga 34 (docs/rosetta.md, M3): Rosetta's data is several aligned
arrays over named dimensions (`source[idiom; language]`), and ML will
bring more (`weights[layer; expert; in; out]`). With the Rosetta
program as the case, decide with the user whether X_eTaL wants to
associate coordinates with dimensions (selection by label, alignment
by name, an axis's names printed with its values) and how the
decoration system would spell it; commit to nothing from this one use
case. The result is a decision in lang-choices.md, possibly "not yet".

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | axes-survey | What Rosetta does today (indexes found by search, names carried beside), what xarray, Dyalog's and BQN's conventions do; the frictions from dogfooding.md. |
| 2 | axes-decision | With the user: a design or a deferral, recorded. |
| 3+ | axes-* | If decided: the implementation, test-first, with Rosetta retrofitted. |

## Saga 37 -- xtln (X_eTaL notation: data only, safe by construction)

After Saga 34, and after Saga 36 has decided (docs/rosetta.md, M4): a
serialization of X_eTaL values that keeps what JSON loses (element
type, rank, shape, nesting, the kind of an empty array, dimension
labels if Saga 36 made them) and that cannot execute anything: the
reader's grammar has no call, definition, macro, import, quad or
binding, so a `.xtln` file is as inert as JSON. Designed from the
value model, not from TOML or JSON (the reasons are in research5.txt).

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | xtln-design | Done with the user (2026-12-03): a strict subset of `.xtl`, no new types, objects, tables and dictionaries as tuple conventions, `d_ata<`, `f_ield<`, `[]X_GET` and `[]X_PUT`; lang-choices XN1 to XN12, docs/xtln.md. |
| 2 | xtln-convert | Done (2026-12-03): converters written in X_eTaL (demos/xtln/: Tree, Json, Toml, Yaml, Xtln and roundtrip.xtl, built-ins only) between JSON, TOML, YAML and `.xtln` through a node table; goldens `xtln-u01` to `xtln-u12` show each round trip, `xtln-settings` a hand-written file, `xtln-hostile` a quad refused; every written `.xtln` type-checks; docs/xtln-convert.md. XN6 widened to one-item vectors, XN4 to the `## table`, `## dictionary` and `## tree` lines; security asked by the user, XN13 and XN14 (docs/xtln.md, Security). |
| 3 | xtln-reader | Done (2026-12-03): the component `xtln`: `xetal-xtln` (the reader, over X_eTaL's lexer, with XN14's limits; it refuses control and direction-changing characters), `xetal-xtln-data` (the data model and the canonical writer), neither depending on the evaluator and both building for wasm, and `xetal-xtln-value` (a value as `xetal run` binds it). Property tests: `read (write x)` is `x` over every value kind, no panic on arbitrary or mutated input; the hostile and malformed cases refused with their lines. `xetal data FILE [--types]`; `scripts/check-xtln.sh` (gate, `just check-xtln`) checks the reader against `xetal run` and `xetal type` on the cases and every form the converters write (XN1). XN13 revised by the user: `xetal run` runs `.xtl`, any other file only when executable, an executable `.xtln` or `.xtlm` with a warning (D228). `u_se<` finds only `.xtl` and `.xtlm`, so it never loads a `.xtln`; `[]I_NCLUDE` on one, and a `xetal xtln` converter command, are left for step 4 or later. |
| 4 | xtln-io | Done (2026-12-03): `[]X_GET`, `[]X_PUT` and `[]X_TEXT` in the catalog (XN12, XN15, D229). The type checker records each `[]X_GET` and `[]X_PUT` and fixes its value's type where the program is compiled (a condition read as a Bool; a type left open, or a box holding a tuple, refused there); elaboration passes it as text, so an empty example still says its type. The built-ins (`xetal-xtln-io`, in the component `xtln`) check type, shape and field names with errors naming the file, the entry and the difference; `[]X_PUT` rewrites the file canonically, keeping the other entries; `[]X_TEXT` gives an entry's text for a program with no type to give. Run untyped, the example's value gives the type. Spec cases spec/xtln, goldens `xtln-io-*`, the reference. |
| 5 | xtln-macros | Done: `d_ata<` (XN10) an import whose library the canonical writer writes from the reader-checked file, with camel-case leaves for object fields; `f_ield<` (XN11) for objects `d_ata<` imported, built in beside `u_se<`; the row macros `k_eepRows<`, `o_rderRows<`, `r_ow<` in System.xtlm over a written-out tuple of columns (docs/xtln.md, option c); D230. |
| 6 | xtln-table | Done (2026-12-03): `[]T_ABLE` and `[]L_IST` read a `.xtln` file through the reader and any other as TOML; Rosetta's `data.toml` converted to `data.xtln`, the one database (the stone, the Rust page, and the scripts through the new `xetal data --json`; `idiomNames`, `languageNames` by N1); the canonical writer writes glyphs as themselves and lays out long tuples a part per line (the user, "yes to both"); D231. |
| 7 | exit-status | Done (2026-12-03): `[]E_XIT n : Int -> Never`, status 0 to 255 (else bad-exit); cleanups run, no trap's handler sees it, `xetal` prints nothing and exits with n, the REPL and the live demo show `exit n`; `[]S_IGNAL` refuses the code `exit`; the spec format's `== EXIT`; `demos/cli/greet-exit.xtl` (usage on stderr, status 2); ER5, D232. |
| 8 | xtln-release | Done (2026-12-03): the reference's Data files section (`[]L_IST`, `[]T_ABLE`, `[]X_GET`, `[]X_PUT`, `[]X_TEXT`, with `d_ata<`, `f_ield<` and `xetal data` in its introduction); `docs/literate/xtln.org`; asks G12 and F6 landed; D233. Saga 37 is complete. |

## Saga 13a -- retrofit (newer features in older programs)

Asked for by the user: programs written before a feature existed carry
workarounds for it (two Float planes for a complex number, rows stacked
by hand before `c_at_2`, digit strings written out before `[]D`).
`docs/dogfooding.md` lists each gap a lane met and the workaround it
used; this saga works through that list and an audit of the demos,
libraries, userlibs and literate documents, and rewrites each
workaround with the feature now there, the goldens rebased on purpose
and each change in CHANGES.md. Where the before and after teach
something, a short note keeps both (as `docs/literate/duck.org` does).

| #  | Step slug        | Delivers                                                   |
| -- | ---------------- | ---------------------------------------------------------- |
| 1  | audit            | every workaround found (dogfooding.md and a search of the sources), each with the feature that replaces it; a table in docs/dogfooding.md |
| 2+ | one per feature  | the programs using that workaround rewritten (`c_at_2`, nested arrays and `p_artition`/`m_ap`, `d_isplay`, `[]A`/`[]D`, and so on), goldens rebased |
| n  | retrofit-release | the lesson, CHANGES, retrospective |

From then on, every saga that adds a feature ends with a retrofit step
for that feature (cross-cutting, below).

## Saga 38 -- private names (the h: namespace, before the others)

Decided with the user (2026-10-07); `docs/private-names.md` is the plan
and the source of the rules PN1-PN7: `h:` for file-private definitions
in apps and libraries, never part of what a file offers (PN7: a file's
interface is its `l:` exports or, for an app, its `u:` names and bare
variables); bare top-level functions in a library deprecated (a warning
the gate treats as an error, an MC8 error after one release); importing
an `.xtl` that exports nothing an error. Placed first in the queue at
the user's word, ahead of the asks below.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | private-names-decisions | PN1-PN7 and the MC8 rows in lang-choices and the register; every rule's spec case, pending |
| 2 | private-names-namespace | `h:` private to its file, reserved as an alias, out of every interface (`xetal type`, `xetal doc`), shown by the renderers, the Emacs mode and the REPL |
| 3 | private-names-empty-library | PN4: a library that exports nothing is an error |
| 4 | private-names-migrate | PN2's warning, PN3's message, `xetal migrate FILE` (compiler-based), lib/, userlibs/ and the Rosetta stone migrated, the gate strict |
| 5 | private-names-docs | the tour, the reference and the literate documents write helpers as `h:`; the README and the syntax poster explain `u:`, `l:` and `h:` side by side (the user, 2026-10-07); the siblings told how to migrate (about 70 names); PN2 an error after one release |

Then, from the asks audit of 2026-10-07 (82 asks of seven sibling
repositories, verified against main; 95 by the time the ledger was
refreshed): the ledger refreshed (50 asks added, X_eTaL-gpu and
X_eTaL-fpga given sections, four corrected, the declines recorded with their reasons), the
small fixes it found (D16, E7, D17, `p_ower` with a Bool count, the
quotes lost by `r_ecover<`, two documentation rules), and the CLI as a
library (E3).

Later, after the next release: PN2's warning becomes an error (MC8 row
23, `deprecated-private` an error at the definition, the sibling
repositories migrated by then through the asks ledger's notice), a step
of its own when that release is tagged.

## Saga 39 -- tuples (asks M13 and D7; the first part of Saga 29) (done, archived)

Asked for by the user (2026-10-07) after X_eTaL-ML's train-live had to
pack a network's weights and Adam's two running averages into one
vector of 298 numbers (ask M13: `p_ower` iterates one value, and there
is no product type), the same workaround X_eTaL-demos filed as D7.
Tuples with patterns remove it; records, sums and matching stay in
Saga 29 and build on these types. `docs/tuples.md` is the plan: the
questions TU1-TU12 with a recommendation each, decided with the user at
step 1. Run as lanes/tuples (`agentrail --saga lanes/tuples next`), one
PR per step from the latest main, so it can go on beside the main saga.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | tuples-decisions | With the user: TU1-TU12 (literal, type, patterns, wildcard, mismatches, printing, equality, tuples in arrays, higher-order built-ins, Core, macros, room for records) recorded in lang-choices and the register; every rule's spec case, pending |
| 2 | tuples-values | the comma token, the parenthesized tuple, the Core node, evaluation, printing, the formatter; rejections; `m_atch` on tuples |
| 3 | tuples-types | product types in the checker; `xetal type` prints them; `p_ower` with a tuple state (the M13 repro) |
| 4 | tuples-destructure | patterns in bindings and lambda parameters, nested; mismatches as type errors; hygiene; normalization tests |
| 5 | tuples-in-arrays | boxed tuples (`e_nclose`, `m_ap` returning tuples, DISPLAY), as TU8 decides |
| 6 | tuples-tools | the renderers, the live demo, the Emacs mode, the syntax poster, the reference, `xetal doc` |
| 7 | tuples-retrofit | packed states rewritten (the Rosetta stone's Comparison first); the siblings told how (M13, D7). Narrowed 2026-10-08: the siblings already moved to tuples on their own (X_eTaL-ML training state, X_eTaL-demos boards, X_eTaL-extensions scenes, X_eTaL-libraries docs/tuples.md), and lib/TTTML.xtl with demos/tttml-play.xtl belong to step 091 (rebind-once), so this step does this repository's other packed states only. Done: Comparison and the Mandelbrot demo (D134) |
| 8 | tuples-release | the README tour, a literate document (train-live's step before and after), the register, CHANGES, pages; Saga 29 replanned on these types; the lane archived |


## Saga 40 -- lint (a clippy-style linter, docs/lint.md)

Asked by the user, 2026-10-10: a linter inspired by Rust's clippy.
Decided with the user: design and a first version now; levels set in
the source by comment directives (S12); the first new lints check the
style guide's names (lang-choices section 16).

1. lint-mvp [DONE] (D136): the catalog in xetal-lint (groups, levels,
   explanations), the `lint` component (xetal-linter: `-A`/`-W`/`-D`,
   `# lint:` and `# lint-file:` comments, resolution, placed findings),
   `xetal lint FILE`, `--list`, `--explain`; lints
   `function-name-case`, `mutable-constant`, `upper-case-name`,
   `unknown-lint` beside `shadows-builtin` and `deprecated-private`.
   Goldens lint-*. Branch claude/peaceful-hamilton-g1hdp3; see
   lanes/lint/HANDOFF.md for what its sandbox could not run.
2. lint-run-directives [DONE] (D138): `xetal run`, the REPL, the
   notebook and the live demo honor `# lint: allow` for the warnings
   they print, each by the comments of its own file.
3. lint-unused [DONE] (D139, D140): `unused-binding` (suspicious,
   warn; no opt-out spelling: `# lint: allow unused-binding`), and the
   naming conventions relaxed: `function-name-case` is pedantic.
3a. lint-clean-repo [DONE] (D141): the 15 unused-binding findings in lib/ and
   demos/ (`_ :=` for effect-only locals, allow comments for
   deliberate parameters), then a gate check that `xetal lint` is
   clean over lib/ and demos/.
4. lint-effects [DONE] (D142): `missing-bang` (direct calls only) and
   its converse `needless-bang` (pedantic); demos renamed to match.
5. lint-redundant [DONE] (D143): `redundant-lambda` (`{ x -> f_ x }`
   is `'f_`, `{ x -> x }` is `'i_d`), group complexity, in a new crate
   xetal-complexity.
6. lint-typed [DONE] (D145): lints after type checking: `int-condition`
   (suspicious, warn), a guard whose condition type-checks as an Int, in a new
   crate xetal-typed over `xetal_types::guard_types`.
7. lint-fix [DONE] (D144): machine-applicable suggestions
   (`Diagnostic::with_fix`; redundant-lambda gives one), `xetal lint
   --fix`, and `--format json` (JSON lines) for the Emacs mode and the
   live demo's editor.
8. lint-fix-more [DONE] (D152, D149, D150): name spans in Core,
   `unused-binding`'s `_ :=` fix, rename fixes (`mutable-constant`,
   `missing-bang`, `needless-bang`), findings at the name, `--fix`
   refusing a file git could not restore (`--allow-dirty`), ranges in
   the JSON. The Emacs mode reading the JSON is left for a later step.
10. lint-origins [DONE] (D162; lane lint-capture): each macro call
   recorded in the source map with its `## binds:`; a finding in code a
   macro wrote is `macro-internals` (pedantic), an unread declared
   anaphor `unused-anaphor` (pedantic), never the caller's finding.
11. lint-capture [DONE] (D162; lane lint-capture): `macro-capture`
   (suspicious, warn) in a new crate xetal-origin; lib/Macros.xtlm
   `b_inds<` declares `## binds: x`. Next: read `## takes:` and
   `## uses:` once step 110 lands.
12. lint-xtlm (D168; lane lint-xtlm, branch feat/lint-xtlm-gnxaix):
   lints on macro libraries, from the lint plan's section 4.3:
   `gensym-unused`, `gensym-not-name`, `reject-bad-place`,
   `reject-undocumented`, `reject-unplaced`, `missing-example`, and
   contracts the body contradicts (MC31): `takes-mismatch`,
   `ignored-argument`, `binds-unwritten`; in a new crate
   xetal-macrolint; the repository test lints `.xtlm` files too.
   `b_inds<` declares `## binds: x`.
12. lint-contracts [DONE] (D174; lane lint-capture): each recorded call
   carries its span and `## uses: parsed`; a parsing macro's whole
   expansion is its own (`macro-internals`, no `macro-capture`).
## Saga 41 (proposed) -- spatial equations (paper math to array code, a library)

Proposed after the review of `docs/research8.txt` and
`docs/xetal-spatial-equations-plan.md` (the review: docs/spatial-equations-review.md):
an ML student writes a sum as it is printed in a paper, with its
bounds above and its bindings below, and one macro call gives the
array computation, its LaTeX and an inspectable expansion. The target
is the 2-D CNN cross-correlation `Y[o,h,w] = sum_c sum_r sum_s
X[c,h+r,w+s] W[o,c,r,s]`. A proof of concept made during the review
(`docs/spatial-poc/Spatial.xtlm`, 142 lines) already runs it on main with no
compiler change, so this saga is a library, a demo and a literate
document: every step verifies that its diff leaves `components/`
untouched (the one exception, listing the demo in
`components/web/crates/xetal-web/src/demos.rs`, is a data line, not a
compiler change). Language changes the work runs into are written up
with a failing snippet and stopped at "decide with the user" (step 8);
the one exception is raw strings (ST4, step 1c), which the user decided
during step 1b; nothing else in this saga implements one.

Decided with the user (step 1; D154, docs/spatial.md, the reasons in
docs/eq-rationale.md): it lives in `demos/spatial/`; the call is
`"Y[o,h,w] | O Ho Wo" e:e_q< "sum c:=0..C - 1, sum r:=0..Kh - 1, sum s:=0..Kw - 1 | X[c,h+r,w+s] * W[o,c,r,s]"`
(explicit extents; per-sum bindings, each with its operator word and
inclusive range, outermost first, then the summand); math precedence
inside the strings; an out-of-range index is a run-time error;
`e:e_q<` gives the value, `e:t_ex<` the LaTeX, `e:b_oth<` both; L1
deferred (helpers inline in each expansion). Equations read inside
out, pipelines left to right, X_eTaL right to left: a companion
pipeline macro for ML data flow (initial data, then each transform in
turn), `e:p_ipe<`, was designed with the user in step 1b (D155), and
raw strings (ST4) let a pipeline be written one stage per line (step
1c, a lexer change the user approved). Steps 3 to 5 below read `e:s_um<` as `e:e_q<`
and the three regions as the two of the per-sum form.

Moved (the user, 2026-10-16): the libraries live in sibling
repositories, since they are library code on the language as it is.
The equation macros are `Equations` in X_eTaL-libraries (its Saga 12:
pin, oracle, capture, lowering, latex), written there by this agent;
the pipeline macro, `a_ddAxis` and `nn:b_ias` go to X_eTaL-ML (it
needs `nn:` functions); a future X_eTaL-Math may take over equations
and integrals. Steps 2 to 5b below are done there, not here. What
stays here: raw strings (1c, done), a canary macro library in
`spec/macros/data/` pinning what those libraries rely on (raw
arguments, `[]R_EJECT`, `[]G_ENSYM`, anaphora, located errors), the
shape lint (5c), and the limitations review (8). The order is the
user's: equations, then pipelines, then integrals and numerical
methods (Saga 42, planned in step integrals-plan, after the pipelines).

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | spatial-decisions | With the user: the decisions above, recorded in the decisions register (docs/design.md) and a plan, `docs/spatial.md` (the call, the regions, the lowering, what is not in scope); the review's corrections pinned as tests of the language as it is (spec cases: `e:q<` is not a macro name, `+/`, `X[1,2,3]`, `C-1`, `~(1, 2)`, a call as a macro argument; most exist, add the missing ones); the PoC's behavior as pending goldens under `reg/spatial-*` |
| 1b | spatial-pipeline | Done: the pipeline notation decided with the user from docs/xetal-ml-pipelines-design.md (D155, docs/spatial.md, the alternatives in docs/eq-rationale.md): `@ e:p_ipe< "X \|> ..."` with `\|>` stages, X_eTaL expressions with `it` or a bare function, ` : name`, optional shape annotations; raw strings decided (ST4) for one stage per line; examples' expected outputs in docs/spatial-poc/pipes-oracle.xtl |
| 1c | raw-strings | ST4, test-first (a compiler change the user approved): the lexer reads `r"..."` and `r#"..."#` (verbatim, multi-line, Rust's rules), spans across lines, the formatter keeps the form (round-trip), the decorated renderer, the browser and Emacs highlighting, the reference and README; rejection and ambiguity cases (unterminated, `#` counts, a name touching `"` still reserved otherwise) |
| 1d | code-strings | ST5 (decided with the user 2026-10-17; the blog agent's ask M17): `c"..."` (escapes) and `c#"..."#` (verbatim), multi-line, one level of code, a string whose inside is X_eTaL, the same Char value; the rendered view keeps `c` and the quotes and decorates the inside; lexer, renderer, formatter round trip, expander, Emacs, web, LaTeX gallery, literate exporter; docs/code-strings.md |
| 1e | code-strings-checks | Done (D176): docs/code-strings.md step 112: the inside lexed and parsed with the file, `## takes: code` (MC31 extended), the `string-kind` lint, the ordinary lints inside, a partial type check of the inside as a lambda over `## binds:`, the canonical inside; asks to X_eTaL-ML and X_eTaL-libraries |
| 2 | spatial-oracle | The independent oracle, `demos/spatial/oracle.xtl`: valid cross-correlation by rotations, `t_ranspose` and one `i_nner`; fixtures A (all ones: 8 everywhere), B (560 596 632 / 704 740 776 / 848 884 920, from a run, replacing the plan's wrong numbers) and C (2 output channels, 3 input channels, 2 by 3 kernel, 5 by 6 pictures, shape 2 4 4); goldens first, numbers checked against an independent script recorded in the step summary |
| 3 | spatial-capture | `demos/spatial/Spatial.xtlm`: regions split outside brackets, upper and lower paired by position, names and extents read; `e:d_omains<` gives the descriptors as text for inspection; diagnostics by `[]R_EJECT` at the argument (counts differ, a binding without `:=`, an empty region, a free index without an extent, an index name used twice); `## >>` doc tests and goldens written before the code |
| 4 | spatial-lowering | `e:s_um<`: coordinate grids (`t_able`, `r_eshape`, `o_ffsets`), gathers by Horner's rule with a bounds check per axis, one `'+ r_/_k` per sum (innermost first); one, two and three sums; hygiene (a user `grid`, `a_t`, `k` untouched); results equal the oracle on A, B and C; `xetal expand` goldens of the generated code |
| 5 | spatial-latex | `e:t_ex<` and `e:e_q<` (the pair) from the same parse; goldens of the LaTeX strings; KaTeX accepts them (tools/katex where node is present, skipped otherwise as the gallery is); the value and the LaTeX of one call agree with steps 4 and 2 |
| 5b | spatial-pipeline-macro | `e:p_ipe<` in Spatial.xtlm: splitting on `\|>` outside brackets, braces and strings; `it` stages and function stages; ` : name` and tuple names; rejections at the argument (a value stage without `it`, `it` in the first stage, a name bound twice); shape annotations emit a run-time check; the five examples equal docs/spatial-poc/pipes-oracle.xtl; one-line and raw-string forms; expansion goldens |
| 5c | shape-lint | Approach 8 of docs/type-check-macros.md in `xetal lint`: shape rules per built-in, symbolic extents, pipeline annotations as facts; warns where it proves a mismatch, silent where data decides (the lint lane's area: check lanes/lint first and coordinate) |
| 6 | spatial-report | An inspection report, `e:e_xplain<` (or `--cfg spatial-trace` writing `d_bg<` around each stage): the regions, the descriptors, the generated code, the grid shape and the summed axes, then the result, as text; goldens; the debugger stays Saga 17's |
| 7 | spatial-docs | A literate document, `docs/literate/spatial.org` (the paper equation, the call, the descriptors, the expansion, shapes, the result, the LaTeX drawn), the demo in the live demo's list and with `#!/usr/bin/env xetal`, the reference or README section if step 1 made it a standard library; pages rebuilt (`just pages`); every example run by a golden or doc test |
| 8 | spatial-limits | `docs/spatial.md` limitations: each blocker found (from the review: L1 alias in expansions, L2 short binders, L3 choose indexing, L4 raw strings, L5 punctuation, L6 typed macro arguments, L7 rendering the call; from the Equations case of 2026-10-17: L8 total parsing for macro authors, L9 an unused-argument check in the macro runner, L10 a lint for `.xtlm` readers, docs/type-check-macros.md approaches 9 to 11) with its failing snippet as a pending spec case or golden, the smallest change, the alternatives and a recommendation; **decide with the user**, then stop: an approved change becomes a saga or ask of its own, not part of this one |

## Saga 42 (proposed) -- integrals (convolutions and numerical methods, after the pipelines)

Planned in step integrals-plan (the user, 2026-10-16) from
`docs/convolutions/` (`integrals.md`, the design note; the infographic
`Convolutions and Integrals Explained Visually.png`; the figures in
`integrals-all-graphics.zip`), checked against docs/spatial.md,
docs/eq-rationale.md and docs/type-check-macros.md. It follows Saga
41's pipelines, as the user ordered (equations, then pipelines, then
integrals and numerical methods).

**Goal.** One computation drives four views that agree because they
read the same numbers: the equation as a paper prints it, the
left-to-right pipeline, the expanded X_eTaL, and a Blender animation.
The first deliverable is a 60 to 90 second video comparing asymmetric
1-D convolution, correlation and the continuous box-function integral,
every bar, curve and label computed by X_eTaL.

**What the convolution documents ask for.**

- The convolution family: discrete 1-D, cross-correlation, 2-D image,
  CNN with bias, continuous convolution, separable Gaussian, dilated,
  transposed, circular, FFT and 3-D; each with an oracle, a fixture
  that is not symmetric, and an animation.
- `integral` beside `sum` and `prod` as an operator word, drawn as
  math, with the numerical lowering (rule, grid, tolerance, the
  treatment of infinite bounds) always written by the caller, never
  chosen silently.
- Library operations named in the pipelines: windows (full, same,
  valid), dot products per row, reversal, axis sums, a checked bias
  axis, sampling grids, the trapezoid and Simpson rules, scatter-add,
  circular windows, padding and an FFT.
- A shared trace (stage, source, shapes, axis names, kernel
  orientation, boundary mode, grid, samples, products, contributions,
  result, precision), bounded windows rather than whole tensors, read
  by the Blender scenes and later by Saga 17's debugger.
- `Convolution.xtl` in X_eTaL-extensions' Blender extension computing
  positions, scales, colors, times and captions from X_eTaL arrays
  for `Video.xtl`'s fixed player.

**Corrections to the design note** (it was written before D160 and
before the pipeline names were settled; the numbers below were run
on main while planning):

- The equation macro is `e:e_q<`, not `e:q_<` (D160); `e:t_ex<` gives
  only the LaTeX, so an integral's value needs its own lowering (step 4).
- Pipelines already join through names (docs/spatial.md, Names):
  `... : f_samples |> ... : g_samples |> f_samples * g_samples` is
  rejected only because the last stage neither names `it` nor is a
  function; `it * f_samples` is the stage. Whether a value stage
  that names earlier stages but not `it` is accepted is a decision
  (below), not a grammar refinement.
- The oracle snippets hold: valid windows `2 3 r_eshape 1 2 3 2 3 4`
  by `'+ '* i_nner` with `3 1 r_eshape 3 2 1` give 10 16 (convolution)
  and with `1 2 3` give 14 20 (correlation); `0.5 * '+ r_/ f_loat 0
  0.5 1 0.5 0` is 1.0. They become goldens in step 1.

**What X_eTaL has** (no compiler change needed for steps 1 to 5):
`r_eshape`, `t_able`, `o_ffsets`, `s_elect` (gathers),
`t_ake` with zero fill on either side (padding), `o_-` (rotation:
circular windows), `r_ev`, `i_nner`, `'+ r_/_k` (a sum along an axis),
`t_ranspose`, `f_loat`, `e_xp`, `s_in`, `c_os`, `p_i`, raw strings and
code strings for one stage per line, the equation macros
(X_eTaL-libraries' `Equations`) and the pipeline macro (X_eTaL-ML).

**What it lacks**, each a decision or an ask, not an assumption:

- Complex numbers (Saga 31, undecided): an FFT over real and imaginary
  Float planes works without them but is clumsy; the FFT step waits
  for Saga 31 or is written over pairs, the user's choice.
- Scatter-add (transposed convolution): no indexed amend yet (the
  amend ask, step asks-amend); until then the transposed operator is
  built as the transpose of an explicit forward matrix, which is also
  its oracle.
- `inf` in a bound: no infinite Float literal, and the note forbids
  replacing infinity by finite bounds silently; an improper integral
  needs a written truncation or substitution (decision 3).
- Shape facts for the new helpers in the shape lint (step 115,
  approach 8): windows and padding change extents symbolically.
- A trace format: Saga 41's spatial-report step gives a text report;
  the trace is a data form of the same thing.

**Decisions, taken with the user 2026-10-17** (the integrator's
recommendations, adopted "for now"; each may be revisited when the
step that depends on it begins):

1. Where it lives: `integral` and quadrature in X_eTaL-libraries'
   Equations (one grammar, one reader through `pa:`); convolution and
   window helpers in X_eTaL-ML (they serve `nn:`); no X_eTaL-Math
   until a second math library justifies it.
2. The call: `integral tau:=a..b | f(tau) * g(t - tau)`, read like
   `sum`; the rule and grid as option words in the binding,
   `integral tau:=a..b by trapezoid 64`, with a documented default
   (trapezoid, 64) so the plain form works.
3. Improper integrals: refused, the message naming the two ways out
   (a written truncation, or a change of variables).
4. Boundary modes: `full`, `same`, `valid`, `circular`; no implicit
   default (a missing mode is refused), since defaults differ by
   library and tradition.
5. `convolve` and `correlate`: library macros expanding to `sum`, not
   parser words; the equation grammar stays one grammar.
6. Pipeline stages naming earlier stages: allowed through labels, as
   X_eTaL's own oracle already does (`z |> 'm_ax r_/ it : m |> e_xp z
   - m : e |> ...`, docs/spatial.md): a stage may use `it` and any
   earlier stage's label, and nothing unnamed, so every edge is a
   written name. X_eTaL-ML's topology design (pipeline-topologies.md:
   segments separated by `\`, wiring only at a segment's start through
   a label or a tuple, `pipe:s_ub<` for sub-pipes) makes fan-out,
   fan-in and several outputs declared edges that the diagram, the
   trace and the shape lint all see. (Corrected 2026-10-17 after the
   ML lane's finding; the first wording kept a refusal the oracle never
   had.)
7. The trace: an xtln value (Saga 37) as the one form; text and JSON
   derived from it, so the debugger, Blender and the report read one
   source.
8. FFT: wait for complex numbers (Saga 31); Float pairs now would be
   code to replace.

The questions as they were put:


1. Where it lives: Equations' `integral` in X_eTaL-libraries and the
   numerical helpers beside it, or a new X_eTaL-Math (the plan's
   "future X_eTaL-Math" for equations and integrals); the convolution
   helpers in X_eTaL-ML (they serve `nn:`) or with the math.
2. The `integral` call: `integral tau:=a..b | f(tau) * g(t-tau)` read
   like `sum`, with the rule and grid written how (an option word in
   the binding, `integral tau:=a..b by trapezoid 64`, a separate
   argument, or a named lowering macro).
3. Improper integrals: refused, or allowed only with a written
   truncation or change of variables.
4. Boundary modes: names (`full`, `same`, `valid`, `circular`) and
   which is the default, if any (the note says none implicit).
5. Convolution versus correlation as words (`convolve`, `correlate`)
   expanding to `sum`/`integral`, as library macros, not parser words.
6. Pipeline value stages that name earlier stages but not `it`
   (docs/spatial.md rejects them today; accepting them would make a
   join read as the paper's product), in X_eTaL-ML's pipeline macro.
7. The trace's form: text (spatial-report), an xtln value (Saga 37),
   or JSON for Blender and the debugger.
8. FFT: wait for complex numbers (Saga 31) or Float pairs now.

**Steps** (each test first: goldens or doc tests with the oracle's
numbers before the code; the convolution documents' fixtures are
asymmetric; no `components/` change unless a decision above makes
one, which then becomes its own step):

| Step | Slug | Repository | Content |
| ---- | ---- | ---------- | ------- |
| 1 | integrals-decisions | X_eTaL | Decisions 1 to 8 with the user, recorded in the register and in a `docs/integrals.md` (this repository's normative page; the note in docs/convolutions/ stays as given); the design note's snippets as goldens (`reg/integrals-*`: 10 16, 14 20, 1.0) |
| 2 | conv-1d | where decided | Discrete 1-D: windows full/same/valid (shapes `L+M-1`, `L`, `L-M+1`), convolution and correlation, the asymmetric fixture (`[1,2,3,4]` by `[1,2,3]`: full `1 4 10 16 17 12`, valid `10 16` and `14 20`); an independent oracle (direct sums, and a Python check recorded in the step summary); rejections (kernel longer than the signal in valid mode, an unknown mode) |
| 3 | conv-2d | where decided | 2-D and CNN with the bias on the first axis (`O`), checked, never broadcast: the triple sum equals Saga 41's fixtures A, B, C through `e:e_q<`; true convolution reverses the spatial kernel axes only; orientation tests; a bias of the wrong length refused |
| 4 | integrals-quadrature | where decided | `integral` in the equation grammar: LaTeX `\int_{a}^{b}`; the value by the written rule (trapezoid, Simpson), exact on constants and lines (trapezoid) and quadratics (Simpson), convergence order shown on a smooth function; the box-function convolution converging to the triangle `t`, `2-t`; endpoints and discontinuities by the documented sampling policy |
| 5 | conv-variants | where decided | Separable equals direct (within a stated tolerance), dilated (distinct from stride), circular (modular oracle), transposed (the transpose of an explicit forward matrix, output padding), each with an oracle; FFT per decision 8, with insufficient padding shown to alias |
| 6 | integrals-trace | where decided | The trace per decision 7 for one pipeline: each stage's name, shape, axis names, boundary mode, grid and a bounded sample; goldens of the trace; the same numbers as the result |
| 7 | integrals-video | X_eTaL-extensions | `demos/Convolution.xtl` and the three demos (1-D, 2-D, integral) reading the trace; literate documents; the first deliverable video; an ask filed there, not done here |
| 8 | integrals-docs | X_eTaL | The reference or README section for what landed, the live demo entries (`demos.rs`, `#!/usr/bin/env xetal`), pages rebuilt; every example run by a golden or doc test |
| 9 | integrals-limits | X_eTaL | What the work ran into (complex numbers, amend, infinite bounds, shape facts for windows), each with a failing snippet, the smallest change and a recommendation; decide with the user, then stop |

**Asks received** from the blog's agent (2026-10-19, writing about
continuous equations), with their state here:

- B1. Type errors from a notation macro should point at the term
  inside the string, not at the call or the expansion: planned as
  type-check-macros approach 3 (located errors for transformed text, a
  hook in the macro phase), the next change decided with the user
  after approaches 9 and 10 landed; it joins the spatial limitations
  review (step 118).
- B2. A code string passed on a notation side (`## takes: text
  notation`) should get the `string-kind` fix ("drop the `c`"), not
  the lexer's error about an inside that is not X_eTaL: a refinement
  of step 112's checks (the lint knows the side's kind; the lexer
  runs first today); small, for the lint lane.
- B3 and B4 are the Equations library's (numerical diagnostics; the
  planned notations) and are filed in X_eTaL-libraries' plan.

**Asks** this saga will send (filed in the target repository's
`docs/xetal-asks.md` when step 1 decides where things live):
X_eTaL-libraries or X_eTaL-Math, `integral` in Equations; X_eTaL-ML,
the window and bias helpers as pipeline stages; X_eTaL-extensions, the
Blender scenes. None is asked of this repository yet, so the asks
ledger (docs/asks.toml) is unchanged.

## Saga 32 -- xetal doc (a cross-reference, before the launch)

The user's idea (2026-10-04): a generator, like rustdoc or JavaDoc,
that takes a program, expands every macro, follows its `.xtl` and
`.xtlm` imports into the libraries and `System.xtlm`, and builds an
indexed, searchable site, so a reader can follow a non-trivial program
down into all the X_eTaL beneath it in small, commented pieces. It
lives in this repository, as rustdoc ships with rustc: it needs the
expansion map, library lookup, inferred types, spans and the
decorated renderer, all internal and still changing.

Doc comments (S9): `#` ignored, `##` documentation, `###` sections,
`## >>` example transcripts (doctests follow as step 6).

1. doc-model: doc comments as S9 decides, and
   `xetal doc FILE --json`: every item (name, kind, inferred type, doc
   comment, source, expansion, place, uses).
2. doc-site: `xetal doc FILE --out DIR`, a static site in rustdoc's
   style, source drawn decorated, every name linked.
3. doc-macros: each macro call expands in place, linking into its
   definition (`.xtlm`, `System.xtlm`), nested to their depth.
4. doc-search: by name and by type (Hoogle-like), over the program,
   its libraries and the built-ins.
5. doc-release: `just doc` builds pages/doc for lib/ and two showcase
   programs, linked from the README, Help and the front door.
6. doc-tests: `xetal doc --test` runs every `## >>` example in its
   file's context and compares what it prints; the gate runs it over
   lib/ and System.xtlm.
7. doc-everywhere (the user, 2026-10-04): a cross-reference site for
   every library, app and demo, here and in each sibling repository.
   Each repository hosts its own, one per program or library, under a
   repository index page; this repository's site adds an uber index
   linking every repository's index, its own included. The siblings
   run `xetal doc` from their vendored xetal; how they vendor it (today
   X_eTaL's whole source tree, tracked, about 4 MB each, pinned to
   different commits) is decided (the user, 2026-10-04,
   docs/vendoring.md): each sibling tracks one line, the known-good
   X_eTaL commit, clones this repository into a gitignored work
   directory, checks that commit out, builds it, and symlinks to the
   fresh binary; the tracked vendor/xetal copies go. (This replaces
   the released-binary idea of the same day; agentrail step
   release-binaries is closed as superseded when reached.)
8. rustdoc (the user, 2026-10-04): the implementation's own
   cross-reference, `cargo doc --document-private-items` over every
   component into one site with one search index, published as
   pages/rust/ by `just pages`; an ask to X_eTaL-extensions for the
   same, linked to this site.

## Saga 28 -- learn X_eTaL (a self-paced course, REPL and browser)

Asked for by the user (2026-10-03): a self-paced interactive course
that works in the REPL and in a REPL in the browser. A course cannot be
an X_eTaL program checking what is typed (that needs execute, reserved
in QD3), so it is a feature of the REPL; the steppable evaluator and
the terminal (Saga 25) make the browser REPL cheap, the same session
as the CLI's. Decided with the user: right after Saga 25. The engine
and the first course live here, so the gate checks every lesson
against the language. The APL educational workspaces (COURSE, LEARN,
DRILL; Saga 11) are translated to teach X_eTaL, and become courses in
this lesson format; later courses (ML, macros) can live in the
repositories whose subject they teach, as lesson files loaded like
libraries.

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | browser-repl | A REPL in the live demo (a REPL button or a Learn entry): `xetal-repl`'s session in the terminal pane, typed lines drawn decorated, results shown as at the CLI. |
| 2 | lessons | The lesson format (plain text files: an explanation, a task, how the answer is checked - by value and by type -, hints) and `xetal learn` at the CLI: each typed expression checked, a hint after a wrong try, progress remembered (a file; local storage in the browser). |
| 3 | first-course | 10 to 15 short lessons following the tour (numbers and arrays, functions, operands, axes, trains, nested arrays, libraries, input), each ending with something built; every lesson's checks run by the gate. |
| 4 | course-in-browser | Learn in the live demo: the same lessons in the browser REPL, progress in local storage, linked from Help, the README and the start-here page. |
| 5 | learn-release | Docs, goldens, pages, retrospective. |

## Saga 19 -- macros (`.xtlm` macro libraries and long prefixes), right after Saga 25

Asked for by the user (2026-10-02); X_eTaL-libraries files it as asks
X1 (`.xtlm` macro libraries) and X2 (seeing expansions) in its
docs/xetal-asks.md, and its saga 4 (Control and Assert macro
libraries) waits for this one. The design is from its
docs/research.txt. Decisions MC10 to MC13 in
`lang-choices.md` (made with the user the same day). Today the macro
phase (components/macro) knows one macro, `u_se<`, hard-coded in
xetal-names; libraries are `.xtl` only; aliases are lowercase letters
(the lexer and the alias check disagree on uppercase and digits).

| Step | Slug | Content |
| ---- | ---- | ------- |
| 1 | long-prefixes | MC13 test-first: `"combinators:" u_se< "Combinators"`, `b2:`, rejections (`Abc:`, `2b:`) with the lexer and `valid_alias` agreeing; the raw-prefix fallback when a letter has no superscript (render, view, LaTeX, Emacs mode); spec cases and a golden. |
| 2 | lookup-xtlm | MC11: library lookup returns the `.xtl` and/or `.xtlm` of the first directory holding either (files, `userlibs/`, `XETAL_PATH`, standard libraries, the browser store); explicit paths; the not-found message names both; each search tier tested. A `.xtlm` is parsed and its exports listed, not yet run. |
| 3 | macro-calls | MC10 and MC12: a `.xtlm` defines `m:name<` exports (rejections: `l:` names, `m:` names without `<`, `<` names without `m:`, top-level expressions); the call shapes: the names phase looks up `alias:name<` among the imported `.xtlm` exports (monadic and dyadic, string arguments), in statement and expression position, replacing the "only u_se<" error; MC8 rows updated with rejections for each new rule. |
| 4 | macro-engine | Running a macro: a runner injected into the macro phase (it cannot depend on eval) evaluates the `.xtlm` function on the argument strings; the result is re-lexed with spans mapped to the call and expanded again to the depth limit (cycle and depth errors show the chain); `.xtlm` exports are type-checked as text to text. |
| 5 | expand-tool | Ask X2: print the program after macro expansion (spelling to settle with the user: X2 says `xetal --expand FILE`; the CLI's other views are subcommands, `xetal fmt`, `xetal core`), and one call's expansion with where the macro is defined; goldens of expansions. |
| 6 | macro-example | A small macro library for the tests and a demo (X1's `u_nless<` example as the first case) and a literate document. The useful macro libraries (Control, Assert) belong to X_eTaL-libraries, not here. |
| 6a | macros-combinators | The user's idea: `Combinators.xtlm` beside `Combinators.xtl` (one alias, MC11): `c:Y_<` ties the knot at compile time (the self parameter rewritten to the name being defined: named recursion, no lazy parameter or thunks), `c:B_<` and others inline into a lambda; the fibonacci demo's fifth way with its expansion and a timing against `c:Y_`. |
| 7 | user-macros | A `userlibs/` macro library example; the live demo's store and Open menu carry `.xtlm` files. |
| 8 | retrofit-macros | Older programs and libraries rewritten where long aliases or macros read better; goldens rebased on purpose. |
| 9 | macros-release | README tour, reference, design.md register, CHANGES, pages, retrospective. |

### Saga 19 retrospective (the macros lane)

Worked as a parallel lane (`lanes/macros/.agentrail`, archived), one
PR per step from #41 to #71, reordered twice by the user as it went:
system macros first, then `.xtlm` libraries end to end, then the
Rust-like system macros as a launch goal, then hygiene. 26 steps
landed where 9 were planned.

Delivered:

- The macro phase expands every call through one table: the system
  macros written in X_eTaL in `lib/System.xtlm` (`i_f<`, `u_nless<`,
  `e_ach<`, `f_ormat<`, `d_bg<`, `a_ssert<`, `p_anic<`, `t_odo<`,
  `l_ine<`, `f_ile<`, `i_nclude<`, `c_fg<`, `e_rror<`; `u_se<`
  declared by a signature line) and macro libraries of your own
  (`.xtlm`, found with the `.xtl` under one alias), run when the
  program is expanded, to a depth of 32.
- `xetal expand FILE` and the spec `== EXPAND` section; an expansion
  keeps a byte map, so errors in a macro's argument are reported inside
  the string; hooks (`[]R_EJECT`, `[]S_TATEMENT`, `[]F_ILE`, ...) give
  macros what only the compiler knows; `@` for a side that takes
  nothing, and as a lambda parameter (L6 extended).
- Automatic hygiene with declared anaphora (`## binds:`), long
  namespace prefixes (MC13), Combinators.xtlm, Macros.xtlm and
  userlibs/Repeat.xtlm as examples, `.xtlm` in the live demo, and
  `##` doc comments with `## >>` examples, each checked to run.

What went well:

- Writing the system macros in X_eTaL (step 8) removed the Rust
  generators and proved the facility on itself: every later macro was
  a few lines of `lib/System.xtlm` over a hook.
- The byte map from the expanded text to the text as written paid for
  itself three times: error locations, `xetal expand`, and hygiene.
- Spec cases with `== EXPAND` pinned each expansion before its
  implementation, and every expansion stayed unchanged through the
  System.xtlm rewrite and hygiene.

What to watch:

- Telling the call's text from the macro's own is a heuristic on text
  (whole arguments, then runs of three bytes); a one- or two-character
  argument the macro also writes is not protected by hygiene. Macros
  over token trees would close this, at the cost of a second
  macro-writing style.
- Each macro call runs its library's program once; fine for the
  examples, worth measuring for a library with many calls.
- `c:Y_<` gave no speed over `c:Y_` (fib 25: 0.43 s against 0.39 s);
  its value is the plain named function it writes.

## Saga 11 -- ports-first (the inventory; teaching moved to Saga 28)

Asked for by the user after Saga 9, sooner rather than later: an
inventory of sw-apl's library 1 and sw-apl-workspaces (every
function mapped to a target file, marked "works now" or "needs
feature X", docs/apl-ports.md). Plotting is not ported here: the
library lives in X_eTaL-libraries (`libs/Plot`), and this repository
adds only the language features it asks for. LEARN, COURSE and DRILL are
not ported to teach APL: the user's intent (2026-10-03, restated
2026-10-04) is that they are translated to teach X_eTaL, in the
classic workspaces' self-paced, interactive style, as courses in Saga
28's lesson format (`xetal learn` and the browser REPL). The course
engine and the core course live in this repository, so the gate
checks every lesson against the language; the sibling repositories
may later add topic courses as lesson files. Reading
input and numbers as text exist already; PLOT's character plots may
call for nested arrays (A7).

## Saga 12 -- ports-now (closed: done here or in the sibling repositories)

The user's APL workspaces have homes now (checked 2026-10-04): RACE in
X_eTaL-games (horse-race); TTTML here (lib/TTTML.xtl, demos) and a
tic-tac-toe in X_eTaL-games; LIFE here (demos, literate document) and
in X_eTaL-demos (life-microscope); BIRDS here (lib/Combinators.xtl
and .xtlm); PLOT, STATS, MATRIX, POLY, MATH and CALC in
X_eTaL-libraries (Plot, Statistics, Matrix, Polynomials, Numbers and
the rest). Nothing is ported again here; this repository adds the
language features the siblings ask for (docs/asks.md). Left: COURSE,
LEARN and DRILL, translated to teach X_eTaL (Saga 28). EDIT is not
ported (the user, 2026-10-04): APL's del editor is not reimplemented;
the split-screen editor already edits at the CLI (`xetal edit`, the
TUI) and in the browser (the live demo, the same panes and preview),
and any text editor works on `.xtl` files.

`lib/Stats.xtl` (the user, 2026-10-04) is this repository's demo
library: a small subset of X_eTaL-libraries' Statistics, loaded only
by an explicit import (`"s:" u_se< "Stats"`, never automatically, unlike
System.xtlm), used by the tour, the literate documents and the doc
tests. A program may use either library (seldom both).

## Saga 13 -- quads (system names), next after Saga 10

APL's quad names, as decided with the user (lang-choices section 13a,
QD1-QD3): `[]` touching a name lexes as one system-name token,
displayed as the quad glyph; the values `[]A`, `[]D`, `[]AV`, `[]TS`
and `[]IO` (always 1); the functions `[]D_L` (delay), `[]U_CS`
(character codes), `[]R_EAD` and `[]V_ALUE` (input, for the course
and drill ports). Each with spec cases, rejection tests (an unknown
system name, a quad function used as a value), types, the view
model's colors and the Emacs mode. Scheduled before the remaining APL
ports (Saga 14), which need them.

Typed execute (asked for by the user, 2026-10-03): APL's execute (the hydrant glyph,
a primitive function running text as code) is hard in a statically
typed language, since the text arrives only when the program runs.
Planned as typed execute, one step of this saga, with `[]V_ALUE`
(read a line and evaluate it, QD3) built on it: `[]E_XEC t` takes its
expected type from where it is used (`3 + []E_XEC "4 * 5"` must be
an Int); when run, the interpreter lexes, parses and type-checks the
text against that type (the elaborator passes it, as it passes `Num`
dictionaries), then runs it; a text of another type is a run-time type
error, while the program around it stays fully typed. Decided with the
user at the step: what the text may see (the program's globals only,
or locals too), effects, and the names. Compile-time code building is
the macros' job (Saga 19); the course checks answers itself (Saga 28).

## Saga 14 -- ports-later (closed, see Saga 12)

Everything Saga 14 planned to port has a home (Saga 12 lists where);
the part left is the teaching workspaces, translated to teach X_eTaL
in Saga 28 (`xetal learn` and the browser REPL); EDIT is not ported. The forcing-function rule still holds for
the sibling repositories: a port that cannot be written cleanly names
a missing feature, asked for here and added test-first.

## Saga 15 -- trains (M7)  [DONE, ARCHIVED]

`[F G H]` forks and `[F G]` atop (TR1-TR3), purely by desugaring;
fork-law property test; type errors for ill-typed trains.

Worked as a lane, `lanes/trains/.agentrail` (run agentrail with
`--saga lanes/trains`), one PR per step from main. The parsing and the
desugaring were already done (spec/syntax/train-*.case), so the lane's
steps are: trains-fork-law (property tests that each train equals its
desugared form), trains-errors (an ill-typed train names and points at
the element at fault), trains-docs (reference, README, and a literate
document of trains beside their Combinators birds) and trains-release.

Retrospective (the lane is closed; its saga is archived in
`lanes/trains/.agentrail-archive/`):
- Delivered, in six PRs (#26-#28, #30, #31 and this one): property
  tests that every train shape is its desugaring (fork, atop, dyadic
  fork, long trains, named trains, text); errors spanned by the
  element at fault, with notes giving the train, the element, what the
  train means there written out, and an arity hint for built-ins
  (`xetal-explain`, `Program::annotate`, D46, D47); trains in the
  tour, README, reference, the syntax poster and
  `docs/literate/trains.org` (each train beside its Combinators bird,
  checked to agree); the retrofit (the Stats library and the demos'
  train-shaped lambdas written as trains).
- Two steps were added as the lane went: better diagnostics (the
  user asked for more than a span) and the retrofit (the user's rule
  that a feature saga ends by rewriting what worked around it).
- What worked: the parsing and desugaring were already done, so the
  lane began by proving the law, and the property tests found no bug;
  every error case was a spec case first; a survey of the sources
  (`docs/dogfooding.md`, Retrofit audit) gave the retrofit its list.
- What to watch: a type error in a train is still reported where the
  train is applied, over the whole call and without notes, when the
  mismatch comes from its elements' types together (the mean
  `['+ r_/ / t_ally]` on Floats); that is the checker's error
  locality in general, kept as friction in `docs/dogfooding.md`.
  Previews of the poster need JuliaMono, or the combining underline
  draws as an underscore.

## Saga 16 -- life (M8)

The Life case is active from Saga 6; block, blinker, glider and
random-board goldens (random boards checked against a reference
implementation in Rust test code). No Life-specific code paths.

## Saga 17 -- trace-and-explain

Trace tree (NodeId, span, value, type, shape, children) following the
evaluation order (E4); `xetal explain` prints the right-to-left
derivation; expanded (long-name) printer. A visual stepper, `xetal debug FILE`,
reuses the Saga 7 view model and widgets: the rendered source pane
highlights the node being evaluated (by its span), and the array
viewer shows its intermediate value, stepping forward and back
through the trace tree. A step exposes the trace tree through
`xetal-play` (ask D8 from X_eTaL-demos: a per-operation trace that
programs embedding XeTaL can show).

Done ahead of the rest (step 288, 2026-12-17, the user's request to
satisfy X_eTaL-demos' open asks): `xetal_play::trace(src, seed,
limit)` gives a page each operation of the program's own text in the
order it finishes (line, column, text, the value printed, its shape),
on the steppable machine (D50): an operation begins when the machine
evaluates an application and finishes when a value comes back to the
stack depth it began at; a function value (a function given only some
of its arguments) is not listed; a library's own operations are left
out. The trace tree, `xetal explain` and the stepper stay to do.

## Saga 18 -- transducers (research, then perhaps a library)

Asked for by the user (2026-10-01), to research and possibly
implement, in step with sw-mlpl's planned literate document on
transducers (`../../sw-ml-study/sw-mlpl`, step transducers-literate:
Clojure-style transducers taught without closures, through partial
application). XeTaL has what that design works around: closures,
curried functions, quoted operands, composition and the Combinators
library. A reducing function is `{ a x -> ... }` (accumulator on the
left, item on the right), and a transducer turns one reducing function
into another, so mapping, filtering and their composition are ordinary
higher-order functions.

What the research must settle with the user (each recorded in
lang-choices):

- folding: XeTaL's reduce is APL's (a right fold, no starting value);
  a transducer needs a left fold from an initial accumulator, so a
  built-in or library fold with a seed (and its name) is the first
  decision;
- early termination (Clojure's `reduced`): how a reducing function
  says "stop" (a Maybe-like wrapper, or a flag in the accumulator);
- stateful transducers (taking, deduplicating): state carried in the
  accumulator, or closures over mutable (`!`) names;
- streams: the same pipeline over an array, the lines of a file and
  typed input, in constant memory, which is where transducers beat
  whole-array code.

| #  | Step slug        | Delivers                                                   |
| -- | ---------------- | ---------------------------------------------------------- |
| 1  | research         | docs/transducers.md: Clojure's design, sw-mlpl's plan, APL/BQN folds, what XeTaL lacks; the decisions above put to the user |
| 2  | fold             | the seeded left fold (as decided), test-first, with its type and reference entry |
| 3  | library          | `lib/Transducers.xtl`: mapping, filtering, taking, mapcat, composition, transduce, early termination; each export typed and tested |
| 4  | examples         | one pipeline reused with sum, count, max, collect and join; over an array, a file's lines and typed input; a data-cleaning pipeline feeding a running mean and a histogram; goldens |
| 5  | literate         | docs/literate/transducers.org: the idea, the library, and an honest comparison with the whole-array idiom (masks and reduce), saying when each wins |
| 6  | release          | README, reference, CHANGES, retrospective; lessons fed back to sw-mlpl |

## Deferred (from `lang-choices.md` section 15)

Nested arrays (A7; now in the classics lane), raw strings `r"..."`, Unicode text and complex
numbers via a type-extension mechanism, checked `::` signatures, axes
above 9, count-from-the-end axes, the `_` wildcard
parameter. Each gets a saga (or steps) when scheduled.

## Saga 22 -- speed (vector kernels)

Ask D2 from X_eTaL-demos: whole-array arithmetic costs about 28 to 50
ns per item per operation (measured on 1M Floats), and the
cross-cutting evaluator-speed entry below found the same in TTTML.
Steps: checked-in benchmarks first (elementwise arithmetic, rotate,
reduce and scan with primitive operands, TTTML training); then
elementwise kernels on whole Int and Float arrays; then a primitive
operand of reduce, scan, outer and inner product applied as a vector
kernel; then the retrofit (demos' workarounds) and a release with the
numbers before and after. No language change.

## Saga 23 -- host bindings and native packages

Asks D3 (X_eTaL-demos: bind host arrays into a run of `xetal-play`
and read results after, or keep a session) and E1 (X_eTaL-extensions:
host-registered typed functions, then `[]S_VO` loading a native
package), one design for both. Steps: decisions with the user (the
API for binding typed host values, a session object reusing the
REPL's, the names, the ABI, which X_eTaL-extensions' ABI V1 can start
from); host bindings and sessions in `xetal-play`; host-registered
typed functions; `[]S_VO` and a package manifest (absorbing the
`[]S_VO` part of "Later -- system I/O" below); the retrofit; the
release.

## Saga 24 -- transpose  [DONE, ARCHIVED]

Ask D9 from X_eTaL-demos, and the cross-cutting entry below: `o_\`
(reserved in A2 and B2), monadic transpose of a matrix, the mirror of
rotate, with axis subscripts (their rules confirmed with the user
first); then `[]P_ATH` may accept points as an n by 2 matrix. Needed
by ADVANCEDEX's BIN, FC and INV too. Steps: decisions, transpose,
axes, the retrofit, the release.

Retrospective (worked as the transpose lane; its saga is archived in
`lanes/transpose/.agentrail-archive/`):
- Decided with the user first (B17): `o_\ A` reverses the axes (APL,
  J); a name has one arity, so permuting is a word, `p t_ranspose A`
  (axis i to p[i], no diagonals); `o_\_jk` swaps two axes, and a
  repeated digit is an explicit error, never a swap that does nothing;
  `[]P_ATH` keeps 2 rows.
- Delivered in five PRs (#33-#36 and this one): the `xetal-transpose`
  crate (one `permute` kernel, property-tested), the axis rule, the
  tour, README, idioms and poster, and the retrofit (Mastermind's
  codes, Hanoi's moves, TTTML's position code), outputs unchanged.
- What worked: asking the four questions before any code, and the
  retrofit list from `docs/dogfooding.md`; the question that turned
  out flawed (one name for both monadic and dyadic transpose) was
  caught by B9 and asked again before building.
- Left for later: diagonals (`1 1 t_ranspose M`), if a program asks;
  the X_eTaL-demos attention and PCA demos can now be written.

## Step 248 -- program arguments (the user, 2026-12-03)  [DONE]

X_eTaL-demos' ask D19: a program run in a terminal cannot read its
arguments, so it can take no flags. Decided with the user as QD10
(D224): `[]ARGS`, the words after the program's file as boxed texts.
One step, test-first:

- The catalog: `["[]ARGS", 0, "Box Char"]` in builtins.toml, a value
  read like `[]TS`; the checker types it, the evaluator reads it from
  the host (empty unless a file was run).
- The CLI: `xetal run FILE [ARGS]...` and `xetal FILE [ARGS]...` take
  every word after FILE verbatim (clap's trailing arguments), so a
  `#!/usr/bin/env xetal` script gets its flags; a word that is not
  UTF-8 is an error before the run. `xetal-x` passes them through
  unchanged (it reuses the same parser).
- Tests: spec cases for the type and the empty value; reg-rs goldens
  for `run` with no words, with `-n 5 --verbose`, with `--`, with
  xetal's own options before FILE, and a shebang script; a
  normalization test that `xetal FILE a b` and `xetal run FILE a b`
  agree.
- Docs: reference.md (`[]ARGS`, with an example that reads a flag),
  docs/terminal.md, the CLI help, CHANGES, the asks ledger (D19
  landed), and X_eTaL-demos told.
- Follow-up outside this repo: a Flags library proposed to
  X_eTaL-libraries (flags, options with values, the words left, a
  usage text), on `[]ARGS`.

Done: the catalog entry, the store (`xetal_store::set_args`), the quad;
the command line puts a `--` after FILE (found with clap's own option
table) so every later word is the program's; a non-UTF-8 word stops
the run; goldens args-*, the moved goldens (run-events, run-rosetta-*:
options before FILE) and cli-script-and-command (a subcommand's name
after a script is one of its words). Left: X_eTaL-demos told (D19
landed at their next pin), the Flags library proposed to
X_eTaL-libraries, and an ask to X_eTaL-extensions: `xetal-x` takes its
`--ext` options only before everything else, so a program's words
reach `[]ARGS` untouched, but it turns each word into text lossily, so
a word that is not UTF-8 is replaced there instead of stopping the run.

## Steps 290-295 -- completion, most-likely first (the user, 2026-12-19)

The user asked for a smarter completion in the REPL and the editors,
driven by the shape of the name typed, aware of the search path and
the buffer, and easy to stop. The design is docs/completion-design.md;
it extends xetal-complete and changes nothing in the language. Its
open questions (the REPL's default mode, learned counts, the stop
keys) are settled with the user before step 293.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 290 | complete-rank-session | the ranker; the REPL passes its session, history and search path; `u:` and alias situations |
| 291 | complete-library-index | the search-path index; unimported exports with the `u_se<` line to add |
| 292 | complete-new-names-words | names used but not bound; hippie-style words last |
| 293 | complete-modes-keys | auto, tab and off; Escape and Ctrl-G; the same in every host |
| 294 | complete-command | `xetal complete`, `--serve`, `--index`, reused by `xetal lsp` |
| 295 | complete-emacs-vscode | Emacs completion-at-point and hippie-expand; VS Code |

## Later -- system I/O

After the quads: file functions in the quad namespace (read and write
text and bytes; the web demo maps them to local storage), `[]S_VO`
reserved for channels to special facilities (graphics, a Rust dynamic
library) as the FFI-like escape hatch, and networking as a library on
it (lang-choices section 15). Names to be decided with the user; the
APL ports (Sagas 11, 12 and 14) may call for it sooner.

## Cross-cutting (insert as steps when due)

- the site on gh-pages (step pages-gh-pages, D164; approved by the
  user, 2026-10-08): pages/ untracked on main and published by
  `just publish` to the gh-pages branch, as X_eTaL-demos, -games and
  -libraries do. After the merge, once: `just publish`, switch GitHub
  Pages to the branch, check the live site and /doc.

- editor panes (requested by the user): zoom any one pane to full
  screen and back with Ctrl-T (chosen with the user; Ctrl-F stays
  Emacs forward-char) is done (Saga 9, editor-panes); resizing the
  panes (split ratio, the output pane's height) remains, a natural
  step of the stepping-debugger saga, which reuses the panes.
- transpose: done (Saga 24, B17).
- retrofit (the user's rule, 2026-10-02): a saga that adds a feature
  ends with a step rewriting the programs that worked around its
  absence (docs/dogfooding.md lists them), goldens rebased on purpose.
- tail calls (found streaming tttml-train in the live demo): a
  recursion thousands of calls deep overflows a browser's stack (a
  worker's especially; the CLI runs on a large thread stack), so
  TTTML trains in rounds with `p_ower` instead. Evaluating a call in
  tail position as a loop would let any program recurse that deep.
- fuzzing (`cargo-fuzz` for lexer, parser, fmt, eval) -- after Saga 2.
- evaluator speed (found porting TTTML): a primitive operand of reduce,
  scan, inner product or table (`'+ r_/`, `'+ '* i_nner`, `'m_in r_/`)
  is applied one element at a time through the general call path, and
  most of TTTML's training time is allocation there; applying it as a
  vector kernel instead would speed up every such program.
- nesting depth: done in Saga 3 step 1 (bracket and AST depth limits,
  `too-deep`).
- install tooling: `x_etal` alias next to `xetal` (S7) -- with Saga 2's
  release step.
