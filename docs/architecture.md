# X_eTaL -- Architecture

## 1. Pipeline

```
raw ASCII source
    |  xetal-lex        tokens + spans (decoration -> token class)
    v
tokens
    |  (macro phase)    macro calls expanded (xetal-expand; the system
    |                   macros from lib/System.xtlm); u_se< libraries,
    |                   per-file namespaces
    v
tokens
    |  xetal-syntax     deterministic parse: 0 or 1 tree; boundary
    v                   shapes rejected with specific errors
surface AST
    |  xetal-core       desugar: currying, lambdas, quotes and operands,
    v                   trains by position, guards, statements -> Core IR
Core IR
    |  xetal-types      Hindley-Milner inference (types saga)
    v
typed Core IR
    |  xetal-eval       strict evaluator over Core only (lazy ~ params);
    v                   trace tree later; array kernels from xetal-array
value (+ trace)
```

Side paths:

- `xetal-render`: raw <-> decorated Unicode presentation (lossless),
  LaTeX output, and the canonical (fully parenthesized) printer; an
  expanded (long names) printer comes later.
- `xetal-command`: the command line as a library: `parse` gives the
  arguments as the binary reads them, `run` runs a command against a
  `Host` (its files, output and error streams, a seed), so the binary
  and the browser's terminal share one dispatch; the interactive
  commands (`repl`, `edit`) are the host's.
  A host that brings libraries of its own gives their directories
  with `set_library_path` before `run`: they are searched after
  `XETAL_PATH`'s and before the standard libraries (D268).
- `xetal-collection` (web): X_eTaL-libraries' libraries, their demos
  and data, vendored at a pinned commit in `vendor/libraries`
  (`scripts/sync-libraries.sh`) and embedded in the live demo; the
  store's library finder looks there last (`add_collection`), after
  your files and the standard libraries. The command line does not.
- `xetal-debug` (components/debug): the debugger's core (Saga 43,
  docs/debugger-plan.md): a session over the steppable evaluator,
  driven one transition at a time through the machine's read-only
  `view()`, with stops, breakpoints by file and line, step over, in
  and out, continue, the call stack, scopes and variables a page at a
  time, watches, and breakpoints with conditions and hit counts; every
  debugger front end is a client of it. Beside it `xetal-inspect` (a
  value's summary and its children by page, a frame's own bindings)
  and `xetal-watch` (a watch type-checked against the program, so its
  calls are elaborated as the program's are), and `xetal-travel` (time
  travel: checkpoints of the machine's `State`, each with the slot
  writes to undo, thinned as the run grows, and an output gate that
  shows each byte once): step back, reverse continue and run to step k
  restore a checkpoint and run forward.
- `xetal-shell`: a shell for the browser's terminal page: `xetal`
  and its commands at a `$` prompt (through `xetal-command`), the REPL
  and the editor full screen, keys in and a ratatui frame out; and an
  editor's screen after given keys as text (`xetal edit --screen`).
- `xetal-cli`: the `xetal` binary, a thin shell over `xetal-command`
  with the process as its host, plus the REPL and the editor on the
  terminal.
- `xetal-web` (later): Rust -> WASM playground consuming the public
  library APIs only.

## 2. Workspace layout

The repository is a set of components. Each `components/<name>/` is
its own Cargo workspace holding a few small crates; components depend
on each other by path, and every build lands in one shared `target/`
directory (`.cargo/config.toml`). There is no root workspace:
`scripts/build-all.sh` builds every component and `scripts/gate.sh`
checks every component.

```
.cargo/config.toml         shared target dir for all components
components/
  base/                    xetal-base (spans, NodeId, Diagnostic,
                           LANG_NAME), xetal-catalog (the built-in
                           catalog, generated from builtins.toml),
                           xetal-store (where files live: the disk,
                           memory, or a store the host installs; text
                           and bytes), xetal-program-origin (where
                           each part of the running program was
                           written, its arguments),
                           xetal-clock (the clock []TS and []D_L read:
                           the system's, or one the host installs),
                           xetal-replay (a run run again: pictures
                           shown, lines read and files written once;
                           marks a debugger goes back to),
                           xetal-binary (files of bytes in any store:
                           a part of a file, bytes kept as marked hex
                           by a store that keeps text)
  expand/                  xetal-mapped (a text with a map back to
                           where each byte was written), xetal-expand
                           (macro calls found and replaced by what
                           their macros give, to a depth limit)
  lookup/                  xetal-lookup (where libraries and macro
                           libraries come from: disk, the store,
                           built in; found together, MC11)
  macro/                   xetal-sources (several files as one combined
                           text with a source map back to file, line
                           and column), xetal-names (one file: its
                           imports, definitions and renamed names),
                           xetal-macro (loading the files into one
                           program; macro libraries loaded and their
                           macros called), xetal-program (a program
                           with its libraries, lowered, errors
                           located; or a library file on its own;
                           macros run),
                           xetal-libs (the standard libraries, lib/,
                           built in), xetal-notations (a loaded
                           file's notation calls with their
                           drawings, MC32)
  syntax/                  xetal-token (tokens, lexer errors),
                           xetal-lex (lexer), xetal-ast
                           (surface AST, printer), xetal-syntax (parser)
  core/                    xetal-ir (Core IR, printer, walk), xetal-core
                           (desugaring), xetal-explain (notes for
                           errors in trains), xetal-lint (the lint
                           catalog and its passes over Core),
                           xetal-bang (the effect lints),
                           xetal-complexity (the complexity lints)
  render/                  xetal-render: decorated, LaTeX, canonical
  xtln/                    xetal-xtln-data (a .xtln document as
                           data: entries, values, types; the canonical
                           writer, XN5), xetal-xtln (the reader: XN6's
                           forms through X_eTaL's lexer, nothing run,
                           limits on size, depth, items and strings,
                           XN14), xetal-xtln-value (a value as the
                           runtime value xetal run binds, XN1; what
                           xetal data prints), xetal-xtln-io
                           ([]X_GET, []X_PUT, []X_TEXT, XN12),
                           xetal-xtln-lib (a file as the library
                           d_ata< imports, its leaves, f_ield<'s
                           lookup, XN10, XN11, and a file as JSON
                           for xetal data --json); no evaluator in the
                           first two or the last, which build for
                           wasm
  view/                    xetal-view: the front-end-agnostic view
                           model (styled segments, classes, raw <->
                           rendered map, ANSI output); xetal-grid:
                           values laid out for display; xetal-diagram:
                           annotated SVG diagrams of a line of source;
                           xetal-notate: notation calls overlaid on a
                           view (the LaTeX a library drew as one math
                           box, or the strings marked; MC32)
  types/                   xetal-ty (types, unifier, schemes),
                           xetal-prim-types (built-in types, read from
                           catalog signatures),
                           xetal-elab (number-type elaboration),
                           xetal-types (inference, checking)
  eval/                    xetal-array (dense arrays, layout),
                           xetal-progression (a range kept as start,
                           step and count until its items are needed),
                           xetal-value (runtime values, printing),
                           xetal-arith (scalar rules, scalar extension),
                           xetal-struct (structural built-ins), xetal-assemble (amend and mix),
                           xetal-eval (running a program: the API the
                           CLI, REPL and live demo call)
  step/                    the steppable evaluator (D50): xetal-frame
                           (the state as data: the control in hand and
                           the frames of pending work, traps included),
                           xetal-step (Core run by an explicit machine
                           over those frames, in slices; an error
                           unwinds to the nearest trap, a warning runs
                           the handler in place), xetal-kernel (the
                           higher-order built-ins as kernels: each call
                           of an operand is a step of the machine),
                           xetal-prim (the first-order built-ins
                           called on values), xetal-range (the
                           built-ins that keep a range a progression,
                           and where one is made into its items),
                           xetal-own (arrays with one owner changed in
                           place: a `!` variable updated from itself,
                           and each local's last use, found in Core,
                           moving its value; D236)
  hof/                     xetal-hof (higher-order built-ins: reduce,
                           scan, power, rank, dispatch; each a kernel whose
                           operand calls the evaluator makes), xetal-map
                           (item by item: each, table, inner), xetal-window
                           (n-wise reduction)
  search/                  xetal-search (search and order: index-of,
                           member, unique, sort, grade, where)
  radix/                   xetal-radix (encode and decode in a mixed
                           radix: e_ncode, d_ecode)
  bits/                    xetal-bits (bitwise operations and shifts
                           on the Int and the Byte, B34; the Byte
                           conversions i_nt, b_yte, b_yteWrap, T12)
  draw/                    xetal-svg (the pieces: shapes and cells,
                           colors, SVG elements, frames in turn),
                           xetal-draw (grids, large grids as images,
                           paths; no knowledge of the language)
  system/                  xetal-encoding (text files in an encoding:
                           []N_GET, []N_PUT, []N_GETE, []N_PUTE),
                           xetal-system (files, the keyboard, numbers as
                           text: []R_EAD, f_ormat,
                           n_umbers; graphics: []G_RID, []S_HOW),
                           xetal-quad (system values, character codes
                           and the clock: []A, []D, []AV, []IO,
                           []U_CS, []U_CHAR, []TS, []D_L; errors of
                           one's own: []S_IGNAL, the Error readers
                           and the Outcome constructors; events:
                           []E_VENT and its readers), xetal-table
                           (tables from TOML and .xtln files,
                           strings only: []L_IST, []T_ABLE), xetal-source (source
                           text as data: []V_IEW)
  rosetta/                 xetal-rosetta (the Rosetta stone's page: a
                           Yew host around demos/rosetta/rosetta.xtl,
                           run by web's worker with frames; the page
                           carries events, nothing else)
  axes/                    xetal-rotate (rotate and reverse along the
                           leading axis), xetal-axes (axis subscripts:
                           the move-to-front rule)
  console/                 the terminal interactive programs run in
                           (Saga 25, after web-sw-tos): xetal-screen
                           (styled character cells, wrapping,
                           scrollback), xetal-lineedit (browser keys
                           translated, a line editor with history);
                           plain Rust, tested natively
  tui/                     terminal front end (ratatui): xetal-buffer
                           (text and cursor), xetal-keys (nano-like
                           keymap as data), xetal-panes (ASCII and
                           rendered panes), xetal-term (terminal
                           guard), xetal-edit (`xetal edit`)
  line/                    xetal-line: the REPL's live line editor
  docexpand/               xetal-docexpand (each macro call of a file
                           with the text its macro gave, nested to
                           their depth: what `xetal doc` shows in place)
  doc/                     `xetal doc` (Saga 32): xetal-doccom (doc
                           comments, S9: the `##` block above a
                           definition, the file's block, `###`
                           sections, `## >>` examples), xetal-doc (the
                           model: every item of a program, of the
                           libraries and macro libraries it imports
                           and of System.xtlm when it calls one, with
                           type, doc, source and resolved uses; JSON),
                           xetal-doclink (every name in a source linked
                           to what it names: an item, an import's
                           export, a system macro, a built-in; locals
                           left alone; where each item is used),
                           xetal-dochtml (source drawn decorated with
                           links, numbered lines, doc prose, examples,
                           anchors, the light and dark stylesheet),
                           xetal-docsite (the static site: index, a
                           page and a source page per file, built-ins),
                           xetal-doctest (S10: each doc block's
                           examples run as one session, compared
                           with the output shown)
  docsearch/               xetal-docsearch (`xetal doc --out`'s search:
                           the index of every item and built-in, by
                           name and by type, Hoogle-like, searched by a
                           plain script)
  complete/                xetal-complete (completion for the editors:
                           the candidates for the word at the cursor,
                           from the catalog, the libraries, the lint
                           directives and the text; pure, so the live
                           demo, xetal edit and the REPL share it)
  lint/                    xetal-linter (`xetal lint`, the driver:
                           levels from -A/-W/-D and # lint: comments,
                           findings placed in the file; docs/lint.md);
                           xetal-report (the report an editor shows:
                           the findings as lines with their level, the
                           count, the text with the fixes made)
  katex/                   xetal-katex: a notation's LaTeX typeset to
                           HTML by the page's KaTeX (from wasm; the
                           escaped LaTeX without it)
  web/                     xetal-play: the live demo's engine
                           (decorate, check, run; libraries and files
                           from the installed store, then the standard
                           libraries); builds for wasm32;
                           xetal-trace (a run's operations, each with
                           its place, text and value, in the order
                           they finish: xetal_play::trace);
                           xetal-webclock (the browser's clock, which
                           the worker installs); xetal-webstore (local
                           storage as the program's files, the store
                           the page installs); xetal-demos (what the
                           live demo offers, no browser in it: the
                           demos, Open's list, the libraries seeded
                           among your files and upgraded when never
                           edited, the shell's files); xetal-webkeys
                           (keys, panes and their focus, the pages
                           shown in place of the editor); xetal-web
                           (the editor page, running and saving)
  cli/                     xetal-command (the command line as a
                           library), xetal-shell (the browser
                           terminal's shell), xetal-words (a command
                           line split into words as POSIX does), xetal-cli (`xetal` binary +
                           tests/spec.rs harness), xetal-spec (case files),
                           xetal-repl (interactive session)
docs/emacs/                xetal-mode.el, ob-xetal.el (Org Babel), ERT tests
docs/literate/             literate Org documents (tour.org), results recorded
spec/                      language spec corpus (*.case files)
reg/                       reg-rs baselines (*.rgt, *.out, *.err) - committed
demos/                     executable .xtl demo scripts (reg-rs goldens)
scripts/                   build-all, gate, check-locks, reg-rs helper
docs/                      PRD, design, architecture, plan, research
```

Growth follows the sw-checklist limits by expanding up and out, never
by merging: a module with too many functions gets a sibling module, a
crate with too many modules a sibling crate, a component with too many
crates a sibling component (target gates: 25 lines per function, 5
functions per module, 5 modules per crate, 5 crates per component;
`lib.rs` holds only `mod` and `use`). Lists live in data files turned
into Rust by `build.rs` (the built-in catalog: `builtins.toml` ->
`OUT_DIR` -> `include!`), dispatch is by table or one-line arms, and
CLI behavior is pinned by reg-rs goldens rather than hand-written test
code. Each component has its own `Cargo.lock`;
`scripts/check-locks.sh --fix` refreshes locks after a manifest
change.

Build provenance (the build host, the short commit and the build time,
in `xetal --version` and the live demo's footer) comes from the
`build.rs` of `xetal-command` and `xetal-chrome`: `hostname`, `git
rev-parse` and the clock, each overridden by `XETAL_BUILD_HOST`,
`XETAL_BUILD_SHA` or `XETAL_BUILD_TIMESTAMP` when set (for a repository
that vendors X_eTaL, where `git` would report its own commit).

The display-name constant `xetal_base::LANG_NAME` lives in
`xetal-base` (kept tiny, depended on by all).

## 3. Dependency rules

```
base -> lex -> syntax -> core -> ty -> types -> eval -> cli / web
base -> render (depends on lex + syntax + core for printers)
base -> array  (depends on nothing else; peer of the front end)
spec           (no deps; dev-dependency of cli for the spec harness)
eval -> array
```

- `xetal-array` knows nothing about syntax; the evaluator maps
  `PrimId` to kernels.
- A range (`r_ange`, `o_ffsets`) is a `Value::Range`, a progression,
  invisible to the language: `xetal-range` keeps it one through take,
  drop, reverse, an Int shift or scale, count, shape, first, sum,
  select, membership and index, and makes it items (`dense`) where
  anything else needs them: every other built-in, an array's items, a
  guard, a kernel's operand result and a printed value (D211).
- The evaluator never sees surface syntax or source spelling.
- Each crate owns its own error type; all convert to
  `xetal_base::Diagnostic` (code, message, primary span, notes).
- No crate may panic on user input; errors are values.

## 4. Test architecture (tests are the spec)

Four layers, all run by `cargo test` in each component (or
`scripts/gate.sh`) except reg-rs:

1. **Unit tests** inside each crate (TDD inner loop).
2. **Spec corpus** `spec/<area>/*.case`, driven by a harness in
   `xetal-cli/tests/spec.rs` (case parsing and checking live in the
   `xetal-spec` crate). A case file has sections, each optional
   except SOURCE:

   ```
   == SOURCE
   u:s_quare := { _r * _r }; u:s_quare 7
   == TOKENS
   ...
   == RENDER
   ...
   == SURFACE
   ...
   == CANONICAL
   ...
   == CORE
   ...
   == TYPE
   Int
   == RESULT
   49
   == ERROR
   (expected diagnostic code + message, instead of RESULT)
   == EXIT
   (the exit status `[]E_XIT` ended the run with; nothing on stderr)
   == STATUS
   pending   (acceptance test not yet expected to pass)
   ```

   Areas so far: `lex/ render/ syntax/ ambiguity/ eval/ integration/`
   (later: `types/ arrays/ combinators/ trains/`). A `pending` case must
   still FAIL; the harness errors if a pending case unexpectedly
   passes, so flipping it to active is a deliberate commit. The Life
   acceptance case exists from the first saga as `pending`.
   `XETAL_BLESS=1 cargo test` rewrites expected sections (reviewed as
   diffs; never bless blindly).
3. **Property tests** (proptest): render round-trip, fmt/parse
   round-trip, rotate inverse, shape/reshape, reduce/concat, scan
   last == reduce, currying, sugar normalization, fork law.
4. **CLI goldens** with `reg-rs`: each demo command
   (`xetal eval ...`, `xetal run demos/*.xtl`) is a reg-rs test whose
   baseline lives in `reg/` (set `REG_RS_DATA_DIR=reg`). Only `.rgt`,
   `.out` and `.err` files are committed; `*.tdb*` are gitignored (reg-rs
   regenerates them from `.rgt`). Helper: `scripts/reg.sh`.

The gate also runs every `just` recipe (`scripts/just-smoke.sh`): the
file recipes (`show`, `pp`, `run`) on every demo, the others on a
sample, the rest skipped with a reason; a new recipe fails the gate
until it is added there.

Unit tests live in each crate's `tests/` directory (public API only)
so source modules stay small: `sw-checklist` (run by
`scripts/gate.sh`) fails a module over 7 functions, a crate over 7
modules or a function over 50 lines.

Later: `cargo-fuzz` targets for lexer, parser, `fmt`, and evaluator
(never panic; `parse(fmt(parse x)) == parse x`).

## 5. CLI surface

```
xetal lex    <FILE|-e EXPR>    token dump with byte spans
xetal render <FILE|-e EXPR>    decorated Unicode (--raw back, --latex)
xetal parse  <FILE|-e EXPR>    surface tree as S-expressions
xetal fmt    <FILE|-e EXPR>    canonical form
xetal core   <FILE|-e EXPR>    Core IR (built-ins marked #)
xetal type   <FILE|-e EXPR>    inferred type of each top-level item
                               (of a library file: each export)
xetal eval   <FILE|-e EXPR>    type-check, evaluate; print each value
                               (--untyped skips the checker)
xetal run    FILE.xtl          type-check and run a script (--untyped)
xetal FILE.xtl                 the same (for #!/usr/bin/env xetal); a
                               file not spelled .xtl runs only when
                               executable (XN13)
xetal data   <FILE|-e TEXT>    a .xtln file's values, read without running
                               anything (--types: each entry's type)
xetal repl                     interactive session (lines from stdin)
xetal diagram NOTES            annotated SVG of a line of source (callouts
                               anchored to its tokens)
xetal doc --json <FILE|-e EXPR>
                               the cross-reference model as JSON: every
                               item of the file, its imports and the
                               system macros it calls
xetal doc --out DIR FILE [MORE...]
                               the same as a static site in DIR (several
                               files make one site; `just doc`: pages/doc)
xetal doc --test <FILE|-e EXPR>
                               run the file's ## >> examples, each doc
                               block one session (the gate runs lib/)
```

Each command runs the earlier stages first, so an early error is
reported by any later command. All outputs are deterministic text so
they can be reg-rs baselines; errors and warnings go to stderr as
`error[CODE]` / `warning[CODE]` with byte spans. When the reader of
stdout goes away (`xetal run FILE | head`), the process ends on
SIGPIPE, exit status 141, with nothing on stderr, as cat and grep do
(`main` restores the default disposition that Rust's runtime
ignores; golden cli-pipe-closed). Pictures shown with `[]S_HOW` are
written as numbered SVG files named after the program
(`life-drawn-1.svg`, ...; `eval-1.svg` for `-e` text) into `--draw
DIR`, else `XETAL_DRAW`, else the current directory, and each path is
reported on stderr as `drawn PATH`; the command line installs this
`xetal_store::Drawing` store, and other hosts install their own
(golden cli-draw). The `just` recipes and the goldens default
`XETAL_DRAW` to `work/draw` (gitignored).

## 6. Web playground (later saga)

Rust -> WASM (same style as the COR24 APL web demo): an editor on raw
text with a decorated overlay, display-mode switcher, role-based
semantic highlighting (value / function / derived / lambda arg /
namespace / axis / unit), hover tooltips (kind, inferred type, long
form, axes, namespace), "why this parse" rule explanation, and a
right-to-left explainer driven by the trace tree showing value, type
and shape of each node (Life shows the nine shifted boards).
