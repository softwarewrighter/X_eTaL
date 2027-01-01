# Changes

Every commit, newest first, grouped by day. Times are Pacific
(UTC-07:00), as committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `demo` demo programs, `docs`
documentation, `design` a language decision recorded, `plan`
saga planning and reordering, `release` milestone release,
`chore` agentrail bookkeeping (step complete, saga archive).

## 2026-12-31

- 20:42 `fix` The UI check's completion scenario types `r_ang`: since the ranking of D259 and `r_ank`, `r_an` offers `r_ank` first, as designed, and the check still expected `r_ange`.
- 20:38 `docs` The pictures the full pages build retakes (the live demo, the font comparison, the syntax poster), as built at 7adabb43.
- 20:26 `chore` Step 305 (run-command) closed.
- 20:26 `feat` Running a command, stage 1 (step 305, QD12, D269): `input []R_UN words` runs a list of boxed texts without a shell and gives `(status, output, errors)`; the left argument is `@` or a text for standard input (a new class, `Input`); refused in the macro phase unless `XETAL_MACRO_RUN=1`, an error in the page. Jobs and `[]P_IPE` are later stages.
- 20:18 `docs` Five literate documents run again (macros, tour, tttml, tuples, xtln): a text in a tuple prints quoted and `c_heck<` is drawn as `t_est<`, as the language has them now; found stale by the full gate.
- 20:06 `docs` QD12 says it is not yet implemented, and docs/status.md is regenerated with it as planned (the full gate found the page stale after the QD12 commit).
- 20:01 `design` Running a command decided with the user (QD12): `[]R_UN` with a list of boxed texts and a three-part result, jobs (`[]S_TART`, `[]W_AIT`, `[]R_ESULT`, `[]S_TOP`) instead of threads, `[]P_IPE`, opt-in in the macro phase; recorded, not yet built.
- 19:58 `fix` The just smoke test knows eight more recipes (lints runs; check-xtln, spot, warnings, toolchain-bump, fonts, ui-check and ui-nightly are skipped with reasons); found by the full gate.
- 19:50 `fix` The just-list golden rebased on purpose: the lints recipe (VX2) added a line; found by the full gate.
- 16:21 `chore` Lane vizforge: step host-library-path complete, the lane saga archived.
- 16:20 `feat` Lane vizforge (D268; X_eTaL-VizForge's asks VX1 and VX2): a host gives the directories of its own libraries with `xetal_command::set_library_path` (`xetal_lookup`'s), searched after `XETAL_PATH`'s and before the standard libraries, so it need not set the variable and run itself again; every crate's manifest has an empty `[lints]` table, kept by `scripts/check-lints.sh` in the gate (`just lints`), so a workspace with `[workspace.lints]` that names these crates gets no warning; the asks ledger gains X_eTaL-VizForge.
- 13:55 `chore` Step 304 closed (agentrail close).
- 13:55 `feat` Step 304 (MC25 amended, D267): `@ i_nclude<` looks for its path beside the file the call is written in, then in each directory of the environment variable `XETAL_INCLUDE`, in order, so a file a build makes or one in a shared tree is included by a relative path; a missing file names the roots it also looked in.
- 13:52 `chore` Step 303 closed (agentrail close).
- 13:52 `feat` Step 303 (QD11, D266): `[]ENV`, the environment as a read-only system value: a matrix of boxed texts with a row for each variable, its name and its value, in name order; no rows in the live demo. A macro body can read it while a call is expanded.
- 13:33 `chore` Step 302 closed (agentrail close).
- 13:33 `fix` Step 302 (D265, QD9 amended; evolving-game's ask EG5): a relative data path (`[]T_ABLE`, `[]L_IST`, `[]X_GET`, `[]X_TEXT`, `[]X_PUT`) is found beside the program, whichever file reads it, so a library reads the file its program hands it; before, it was looked for beside the file making the call (the library). `@ i_nclude<` still reads beside the file the call is written in. A breaking notice for the siblings; the golden data-path-handed is new.

## 2026-12-30

- 20:46 `chore` Step 301 closed (agentrail close).
- 20:46 `fix` Step 301 (D264, evolving-game's ask EG3): a function bound to a name in a body holds the frame of its own name weakly, so a call's arguments and locals go back when it ends; before, a local function that calls itself, one another local function calls, and any under a debugger's journal kept them for the rest of the run (3 GB after 1000 calls given 1 MB each, 23 MB now). A new lint, `mutable-holds-function`, reports the one cycle left (a `!` variable given a function made in its own scope) and says what to write; the `lint-list` golden gains its line on purpose.

## 2026-12-28

- 13:34 `feat` Step 300 (D263, evolving-game's ask EG1): `c_at` and `e_nlist` copy each item once: joining into 200,000 characters by `c_at` takes 0.5 ms, from 1.3, and 600 texts of 170 characters by `e_nlist` 0.25 ms, from 0.5; the asks ledger gains evolving-game.

## 2026-12-27

- 09:07 `fix` American spelling in a completion test (canceled), which the gate caught after step 293's merge.
- 09:04 `feat` Step 293 (D262): completion has three modes, `auto` (the list after a pause, the default in `xetal edit` and the live demo), `tab` (the REPL's default) and `off`, set in `~/.config/xetal/config.toml` or for the session with `)complete` at the REPL; the keys are the same in every host: Escape closes the list for the word, Ctrl-G closes it or steps the mode down; typing never waits for the list.

## 2026-12-26

- 11:16 `feat` Step 292 (D261): completion offers, after `u:` at a line start, the names the text uses but defines nowhere (accepting one writes `u:name := `), and when nothing else matches, the words of the text and the REPL history, the nearest first; no name is made up.
- 11:03 `feat` Step 291 (D260): completion knows every library on the search path: an export of one not yet imported is offered with the alias its header recommends (`v_ari` offers `s:v_ariance`), and accepting it adds the `u_se<` line too (at the REPL the import runs first); the `u_se<` string completes from the whole path; the targets of the completion design are measured by a bench.

## 2026-12-24

- 15:29 `docs` X_eTaL-demos' ask D23 declined: a point-free definition has one type (T6); the ledger gives the reason and the workaround, naming the argument.

## 2026-12-22

- 19:54 `feat` Step 290 (D259): completion ranks the likeliest first (exact prefix, uses, nearness, kind, length, label), so Tab is usually right the first time; the REPL's Tab knows the session's earlier inputs and history and finds libraries on the search path; an alias completes from its first letters, and a library file offers `l:` and `h:`.
## 2026-12-21

- 10:45 `feat` Step 277 (D258): the live demo's notebook shows what each statement bound, a dimmed line under the statement before its output, `m : Int, shape 2 3` or `n : Int = 5`; the worker posts the run's bindings as a new event, the Help dialog says so, and the nightly UI check has a notebook scenario (ui-check's `button`).
- 09:07 `fix` scripts/check-busy.sh counts only a `trunk serve` working in this repository: one in another repository builds in its own target/, yet blocked the gate and the pages, and `just stop-serve` would have stopped it.
## 2026-12-20

- 08:58 `demo` demos/tacit.xtl: tacit programming, each function written pointed (a lambda naming `_r`) and point-free (forks, atops, `c_ompose` and `t_hen`, derived functions, the rank form with a quoted train, `p_ower`, `s_wap`, the Warbler), the two giving the same result; in the live demo's list, the README and a golden.
## 2026-12-19

- 15:40 `feat` `r_ank` over no cells keeps the cells' axes (X_eTaL-tensors' ask T6, A10, D257): f runs once on a cell of fill items to learn the shape of its results, so `s_hape 1 'r_ev r_ank 0 2 r_eshape 1` is `0 2`, not `0`.
- 13:24 `plan` Steps 290 to 295 planned from docs/completion-design.md (docs/plan.md): ranking and the REPL session, the library index with imports, new names and words, modes and stop keys, `xetal complete`, Emacs and VS Code.
- 13:22 `docs` docs/completion-design.md: a proposed completion that ranks the likeliest candidate first, picks its sources from the shape of the name typed (a bare name, `u:`, an alias, `[]`), offers exports of libraries on the search path with the `u_se<` line to add, names used but not yet bound, and hippie-style words last; three modes (auto, tab, off) with Escape and Ctrl-G to stop it; `xetal complete --serve` for Emacs (completion-at-point, hippie-expand) and VS Code. A proposal, not yet a saga step.
- 10:58 `feat` `.xtln` in memory (X_eTaL-libraries' ask X26, XN16, D256): `text []X_READ example` reads a text holding one value by []X_GET's rules, and `[]X_SHOW value` gives the canonical text []X_PUT writes, so a format library reaches the one typed reader without a scratch file. A function given to []X_PUT or []X_SHOW is named as one.

## 2026-12-17

- 20:30 `test` Step 285: the view's property test compares the decorated render with the view as drawn, an applied group's parentheses underlined by their class (c-applied, ANSI 4) where the render writes U+0332; it compared text alone, so it failed whenever a random `)_` lexed. No display changed: the live demo and the terminal underline them by style.
- 16:07 `fix` A trace step keeps the parentheses of its arguments (found by X_eTaL-demos' test of ask D8): `(1 o_- b) + 2 * (b - 1)` was listed as `1 o_- b) + 2 * (b - 1`, since a parenthesized argument's span starts inside the parentheses; its line and column are where the text starts.
- 15:44 `feat` A per-operation trace through xetal-play (step 288; X_eTaL-demos' ask D8): `xetal_play::trace(src, seed, limit)` lists each operation of the program's own text as it finishes, with its line, column, text, printed value and shape, so a page can show the steps of an evaluation instead of printing chosen arrays. A library's inner operations are left out; past the limit the list stops and the run still finishes.
- 13:43 `docs` `needless-apply` says how to keep a long form shown on purpose: `# lint: allow needless-apply` (its --explain and docs/lint.md).
- 11:23 `feat` The lint `needless-apply` (D255; X_eTaL-video's ask V5): `(r_ev)_ 1 2 3` and `('r_ev)_ 1 2 3` warn, and `--fix` writes `r_ev 1 2 3`. `docs` The reference shows the reduce along the last axis at any rank, `1 '{ '+ r_/ _r } r_ank x` (ask V3, which needed no change). lint-list rebased on purpose.
- 09:48 `fix` Standard input from a pipe is read again: `printf "a\n" | xetal run f.xtl` with `[]N_GET "/dev/stdin"` was error[io] (Illegal seek) since step 280 (D254; X_eTaL-video's report). `[]B_GETR` of a pipe reads it in order; `[]B_SIZE` of one is an error, as it has no size.

## 2026-12-16

- 20:36 `feat` A function name underlined on a later letter is an error (step 233, N2, D253; X_eTaL-video's ask V1): `ab_c`, `step_` and `fn_2` are error[bad-name], and the message gives the right spelling. The lint `underline-not-first` is retired; its notice says how to move. lint-list rebased on purpose.
- 17:53 `fix` A function inside a result no longer shows what it takes as `Never` (D252, T11; found with a lens prototype): `{ k -> ('{ v -> v }, k) }` is `(Any a, Any b) => a -> (b -> b, a)`. A value bound to such a result has one type, as every value does (T5). Spec never-nested, reject-value-two-types.

## 2026-12-14

- 20:43 `fix` The live demo upgrades a library it seeded among your files when you never edited it (the user's report: user-macros.xtl failed with error[unused-argument], their browser keeping Repeat.xtlm from before step 110). Every shipped version's hash is listed (seeded.txt, from git history); a test fails until a changed library's new hash is added. `refactor` xetal-web regrouped into three crates: xetal-demos (no browser: demos, Open, seeding, the shell's files; the demo tests moved here), xetal-webkeys (keys, panes, pages) and xetal-web (the page, run.rs).
- 19:45 `feat` Values that print alike told apart (D251, T12, TU6; the user): a Byte prints `0x` and two hex digits (`0x10`, never read as the Int 10), a boxed Byte array's frame carries the mark `x`, and a tuple's text parts print quoted (`(10, 0x10, "10", "0x10")`). Spec byte-display; Byte and tuple cases reblessed; goldens learn-xetal, run-tour, run-echo-tour, bytes-read, bytes-write, xtln-data, xtln-io-read, xtln-io-write rebased on purpose.
- 09:45 `feat` Files of bytes (T12, D250; step 280; reasoning-from-scratch's RX1, landed): `[]B_GET path`, `[]B_GETR (path, offset, length)` (seeks, never reading the rest; `error[past-end]`), `[]B_SIZE path`, `bytes []B_PUT path`. The store's `get_bytes` takes an optional range; the new crate xetal-binary keeps non-UTF-8 bytes in text stores (the live demo) as marked hex. Goldens bytes-read, bytes-past-end, bytes-negative, bytes-write; two spec rejections; reference entries.

## 2026-12-13

- 18:04 `docs` The live demo's README pictures (images/live-demo.png, images/live-demo-phone.png) retaken by the publish that put the font comparison page on the site
- 17:50 `test` The just-list golden rebased for the new `just fonts` recipe (reviewed: the one added line)
- 17:49 `fix` scripts/fonts.py matches an archive's files by pattern, so the font table names Ubuntu Mono's British-spelled license file without the word (the spelling check)
- 17:46 `chore` Step 281 (fonts) closed.
- 17:46 `docs` Fonts: docs/fonts.md and the comparison page (/X_eTaL/fonts/, a new pages part `fonts`, `just fonts`): thirteen free fonts measured from their files by scripts/fonts.py (each pinned by SHA-256 in scripts/fonts/fonts.toml) for the 68 characters the decorated display draws (read from the renderer's glyph tables), the combining underline's placement, the raised digits' heights and code ligatures; tiers (1: JuliaMono, Noto Sans Mono; 2: DejaVu Sans Mono, whose underline is drawn beside its letter, Hasklig, Source Code Pro, SauceCodePro; 3: the rest); pick up to four side by side, in your order, with the look-alikes and a JuliaMono fallback switch; the fonts left out by license; the README's Fonts section rewritten with the tiers and images/fonts-complete.png (also fonts-popular.png, fonts-lookalikes.png)
- 13:26 `feat` The Byte type (T12, D249; step 279): a scalar from 0 to 255, its own element kind (Byte arrays of any rank, padding with 00), in Eq, Ord, Match and Bits, not Num; printed as two hex digits; `i_nt`, `b_yte` (checked, `error[domain]` outside 0 to 255) and `b_yteWrap` (n m_od 256); the bit operations on Bytes (a logical right shift, counts 0 to 8); no literal and no Char conversion. Reference section Bytes, a tour section, docs/xetal-strings.md on bytes as data; the tour goldens rebased for the new section.

## 2026-12-12

- 17:35 `chore` Step 278 (bits) closed.
- 17:34 `feat` Bitwise operations (B34, D248; X_eTaL-libraries' ask X24, landed): a class Bits (Int; Byte with T12), b_itAnd, b_itOr, b_itXor, b_itNot, s_hiftLeft (an error when bits are lost), s_hiftLeftWrap, s_hiftRight, in a new component bits (xetal-bits); ten xors of 32,000 words in 0.02 s against 1.48 s emulated. Spec cases, a Bits section in the reference, architecture and CLAUDE.md list the component; every component's Cargo.lock gains xetal-bits.
- 17:25 `plan` reasoning-from-scratch's asks entered in the ledger (scripts/asks.py lists it; reasoning-from-scratch-asks.md generated), with the user's go-ahead: RX1 planned as step 280 (byte-files, a Byte vector by T12), M16 (Saga 22), E1 (Saga 23) and S11 (Saga 33) planned.
- 17:13 `design` T12, a Byte type (0 to 255, an array kind beside numbers and characters; Eq, Ord, Bits, not Num; checked b_yte, named b_yteWrap, i_nt; no Char conversion, no literal; printed in hex), and B34, bitwise operations in a class Bits (Int and Byte: b_itAnd, b_itOr, b_itXor, b_itNot, s_hiftLeft checked, s_hiftLeftWrap, s_hiftRight), decided with the user; X_eTaL-libraries' ask X24 entered as planned; steps 278 (bits), 279 (byte-type) and 280 (byte-files) added.
- 17:10 `chore` Step 276 (notebook-bindings) closed.
- 17:09 `feat` A notebook reports what each statement bound (D247, ask T5 of X_eTaL-tensors, landed): the machine's hooks take a watch (`xetal_step::Watch`), given the state at each top-level item's start and at the end; `xetal_eval::eval_watching`; a new crate xetal-bindings records each name a statement bound (statement, name, type, shape, value when at most 64 items) into `Run.bindings` from `notebook_to` and `Interactive::notebook`. Step 277 added to show them on the live demo's page. The lock files of libdev and rosetta gain xetal-bindings.

## 2026-12-11

- 20:20 `chore` Step 219 (rank-of) closed: r_ankOf was built by step 274 (586a61ab).
- 20:17 `test` Golden encodings-write passes on macOS too: its od dump is piped through xargs, so GNU's and BSD's spacing both read `63 61 66 e9 0a` (recorded with GNU od in a cloud session at step 240, red on macOS since); rebased on purpose, the bytes unchanged.
- 17:11 `chore` Step 275 (never-tuple) closed.
- 17:11 `fix` Never is not passed into a tuple's parts or a box's item (D246, ask T3 of X_eTaL-tensors, landed): a guard giving a tuple beside a branch that stops is `(Any a, Any b) => a -> b -> (a, b)`, not `Never -> Never -> (Never, Never)`; spec eval/never-structured.
- 16:39 `chore` Step 274 (tensor-builtins) closed.
- 16:39 `feat` r_ankOf (B30), the number of axes, and r_ound (B33), to the nearest Int with a half to the even Int (D245; asks T2 and T4 of X_eTaL-tensors, landed in the ledger): catalog entries, kernels beside s_hape and f_loor, five spec cases, reference entries; reference.md, status.md, asks.md and X_eTaL-tensors-asks.md regenerated.
- 16:36 `fix` t_hen's catalog signature written as the checker prints it, `(a -> b) -> (c -> a) -> c -> b` (the same type, its variables named in order of appearance), so xetal-prim-types' signatures_round_trip passes again (red since step 269); reference.md and status.md regenerated.
- 13:44 `plan` The X_eTaL-tensors asks entered in docs/asks.toml (scripts/asks.py lists the repository; asks.md and X_eTaL-tensors-asks.md generated): T1 declined with the user (the open type is right and general), T2 and T4 planned as step 274 (tensor-builtins: r_ankOf, B30; r_ound, B33 in lang-choices, a half to the even Int, decided with the user), T3 as step 275 (never-tuple, a Never bug in a tuple-valued guard), T5 as step 276 (notebook-bindings).

## 2026-12-08

- 19:15 `chore` Step 273 (idiom-lints) closed.
- 19:15 `design` D244, the idiom lint group: its bar, the audit's verdicts; lint.md lists the three lints, the `idiom` group and a section on idiom lints.
- 19:14 `feat` The idiom lint group (off by default, `xetal lint -W idiom`): `literal-cat` (number literals joined with c_at, side by side), `literal-power` (p_ower with a literal count and a named function, the superscript of D-7), `each-item-by-item` (e_ach with a function that already works item by item); each reported only where the rewrite is exact, in xetal-complexity. Every lint's --explain text now lives in xetal-lint/explain/NAME.txt (all 39 compared unchanged). Golden lint-list rebased for the three new lints; 22 component Cargo.lock files gain xetal-complexity's two new dependencies.
- 19:14 `docs` docs/idiom-lints-audit.md: the idiom-lint candidates checked against the evaluator and counted across X_eTaL and 18 siblings; three kept, three dropped (the identity lambda is redundant-lambda's, composing with the identity is never written, a chaining lambda as a train is a style choice and a fork past two functions).
- 12:45 `chore` Step 272 (reflow-params) closed.
- 12:45 `design` D243 and S2's row: a lambda's parameters may break inside their ( ), and an expansion's layout must parse where the macro's text did; ask M21 (X_eTaL-ML) recorded landed in docs/asks.toml with its repro (asks.md and X_eTaL-ML-asks.md regenerated), status regenerated.
- 12:43 `fix` An expansion's layout (D159) is kept only when it parses where the macro's text did; otherwise the text as written stands (`xetal_expand::kept_layout`, ask M21), so the reflow's promise of the same program is checked. Tests in xetal-expand/tests/layout.rs, one a Net-like step of 13 parameters whose laid-out tuple breaks across lines and parses.
- 12:40 `fix` A lambda's parameter tuple may break across lines inside its ( ) (S2, ask M21): the parser's look-ahead for named parameters stopped at a newline, so `{ (a, b,` then `c) -> ... }` was error[unexpected-token]; a break before `->`, outside the ( ), is still one. Spec cases newline-in-lambda-params (Core as the one-line form's), lambda-params-break, reject-newline-before-arrow.
- 12:30 `chore` Step 271's recorded commit remapped after its branch was rebased onto main (a linear history, so the pull request can be rebase-merged).

## 2026-12-07

- 13:28 `chore` Step 271 (checked-indexing) closed.
- 13:28 `docs` Step 271's docs: decision A12 (lang-choices: indexing fails, never guesses) and D242 (design); the reference's t_akeExact, d_ropExact and i_nBounds? entries, s_elect named as how to index, t_ake and d_rop pointing at the checked cuts; learn-xetal's indexing lines (golden learn-xetal rebased, reviewed: the three new lines' output); idioms rows for indexing and an exact first-n; all-about-functions' error table; lint.md's two lints and the shape lint's new rules; status regenerated.
- 13:25 `feat` Shape lint for indices and cuts (D242): `index-out-of-range` (correctness, warn) where it proves an s_elect index or a_mend position outside its array, or a t_akeExact/d_ropExact count past either end; `cut-past-end` (pedantic, allow) for a t_ake that pads or a d_rop that empties; `shape-mismatch` now also for a_mend values that neither are one nor fill their positions. Cuts and select carry shapes onward. Catalog shape rules select, amend, take, drop, takeExact, dropExact; the shape lints' explanations move to text files (xetal-lint/explain/); golden lint-list rebased for the two new lints.
- 13:19 `feat` t_akeExact, d_ropExact and i_nBounds? (D242): the checked cuts fail with error[index] when the count is past either end, instead of padding or emptying; i_nBounds? gives 1 for each 1-origin index s_elect would find in the leading axis. In xetal-struct's new checked module; spec cases take-drop-exact, in-bounds, and three rejections.
- 12:38 `chore` Step 270 (combinator-order) closed: users fixed here (#206), in X_eTaL-video (a note for its next pin move; its al-10 psi line) and in the blog (four posts corrected with Ed. notes, branch errata/combinator-order-2026-12-07).
- 12:31 `plan` Step 271 revised with the user's decisions: t_ake and d_rop keep APL's padding, checked variants that fail past the end are added and recommended, and the in-range check is a built-in (names to be chosen).
- 12:25 `plan` Step 271 (checked-indexing) added: the recommended way to index that fails, never gives a wrong item (s_elect, a_mend named as the idiom), an in-range predicate (its name asked of the user), and lints that fail earlier when the shape analysis proves an index out of range.
- 12:23 `docs` Step 270's docs: decision CB6 (lang-choices) and D241 (design); combinators-macros-and-trains.md (the order note removed, B's type now c_ompose's, the table row); all-about-functions section 11 (the Bluebird no longer a trap; c_ompose and t_hen beside B and Q); the call, compose and starling diagrams (notes and SVGs) and birds.md.
- 12:23 `docs` images/import-annotated.svg redrawn from its unchanged notes: the renderer had changed how the import line is drawn since it was last generated (scripts/diagrams.sh --check had drifted).
- 12:22 `docs` trains.org and tour.org: the Bluebird, Blackbird, Starling and Phoenix written in Smullyan's order, results re-run (trains unchanged; tour's `'n_eg 'a_bs c:B_ -5` now -5).
- 12:20 `docs` birds.org: the Bluebird, Blackbird and Starling written in Smullyan's order, results re-run and unchanged.
- 12:20 `feat` BREAKING: the Combinators birds read in Smullyan's order at the use site: `'x 'y c:B_ z` is B x y z, x (y z), as `c_ompose` and `[x y]` are (was y (x z): `'n_eg 'a_bs c:B_ -5` was 5, now -5). Birds changed (their leading function parameters now listed nearest-first, bodies unchanged): B, B1, B2, B3, D2, Eh, G, Q, S, Phi, Psi. A call keeps its meaning by swapping its function operands: `'f 'g c:S_ x` for the old `'g 'f c:S_ x`. `c:B_` now has `c_ompose`'s type, `c:Q_` `t_hen`'s; the Owl and every other bird unchanged. Spec combinators.case (same results, operands swapped), the library's examples, demos, goldens type-combinators, run-tour, run-echo-tour, run-functions. Saga step 270.
- 11:32 `chore` Step 269 (then-built-in) closed.
- 11:30 `feat` A built-in `t_hen`, composition in pipeline order: `'f 'g t_hen x` is `g f x`, f then g, as Haskell's `>>>` and F#'s `>>`; `c_ompose` keeps its order (`'f 'g c_ompose x` is `f g x`, as `[f g]`). Its type `(b -> c) -> (a -> b) -> a -> c` lists the function applied last first (F9), so `'g t_hen` is "then g". The operand-on-right lint covers it, with its own message. Decision F10 (lang-choices) and D240 (design); reference, status, all-about-functions section 11, function-design. Saga step 269.
- 11:23 `test` Spec cases for `t_hen` (then, then-partial, reject-then-types), written before it existed; their expected types and error text completed from the first green run after review.

## 2026-12-06

- 11:04 `chore` Step 268 (operand-on-right-lint) closed.
- 11:03 `feat` A lint, operand-on-right (suspicious, warn): `c_ompose` or `i_nner` given a function on its right, as in `('f c_ompose 'g)_ x`, which applies f first, the reverse of the operand form `'f 'g c_ompose x` (the operand nearest the name binds first, F9); either order type-checks, so nothing else caught the swap. Found in Core by its spans after a successful type check (xetal-typed `order`); its explanation shows the operand form that means the same. Silenced by `# lint: allow operand-on-right` or `-A operand-on-right`. demos/functions.xtl's deliberate example allows it; docs/lint.md, all-about-functions.md sections 11 and 14; golden lint-list rebased (its new row). Saga step 268.
- 10:58 `plan` Step 270 (combinator-order) widened (the user): every user of the c: birds found, tested and fixed, the sibling repositories at their next pin move and the blog's combinator posts, corrected with an [Ed. ...] footnote rather than silently rewritten.
- 10:57 `plan` Steps added (the user): 268 operand-on-right-lint, a warning for a function given as the right argument of c_ompose or i_nner (the order trap of all-about-functions.md section 11); 269 then-built-in, t_hen, composition in pipeline order beside c_ompose; 270 combinator-order, the library's birds take their function operands nearest-first (F9), so 'f 'g c:B_ x reads f (g x) as c_ompose does.
- 10:48 `chore` Step 267 (function-docs) closed.
- 10:47 `docs` The function docs revised for clarity, after a review the user asked for, archived as docs/research9.pdf with three pages of corrections appended (every claim checked against the pinned compiler: an unquoted lambda operand is refused; composition exists as c_ompose, trains and lib/Combinators). docs/all-about-functions.md: one value whatever its size, the three layers (written, meant, checked), the six shapes, the terms used instead of "arity", three kinds of order, parameters counted on the type's outer chain, why two kinds of name, generalized is not dispatch, a new section 11 on composition (with the order traps, c_ompose called as a function and the library's c:B_), a row for the unquoted lambda in the errors. New docs/function-design.md: the interface and the binding as two decisions, a decision list, curried, tuple and settings-and-data compared, the definition forms, practices, why the less common forms exist, APL, Haskell and Rust compared; demos/function-design.xtl and golden run-function-design. docs/several-arguments.md: a fourth way, settings and data, and which forms are the same function. docs/combinators-macros-and-trains.md: c_ompose and c:B_ read in opposite orders at the use site. Goldens run-functions, functions-errors, run-apply rebased (new lines and the apply demo's header only). Saga step 267.

## 2026-12-05

- 19:09 `chore` Step 265 (drop-read-cost) closed.
- 19:05 `feat` A read through `d_rop` or `t_ake` costs one item (DS4 follow-up, D239): `n d_rop v` and `n t_ake v` of a stored vector give a window on it (xetal-progression `View`, `Value::View`), which `f_irst`, `s_elect` of one position, `t_ally`, `s_hape` and a further drop or take read directly; every other built-in is given the items, so values are unchanged. A window keeps at least half its vector (else the kept items are copied), so dropping one at a time is amortized one item. DS4's loop through `d_rop` 9.05 s to 0.06 s; popping a 64,000-item queue 16.0 s to 0.16 s. The debugger shows a window or a range as its array. tests/reads.rs and xetal-range's agree test guard it; docs/speed.md, the asks ledger. Saga step 265.
- 18:51 `chore` Step 266 (failing-tests) closed.
- 18:51 `test` Four stale tests fixed, the language unchanged. xetal-dap `a_session_steps_forward_and_back` and xetal-debug's two time-travel tests (`back_then_forward_reaches_the_same_states`, `reverse_continue_stops_where_the_forward_run_stopped`) ran a program that assigns `total!` in a function, which since M6 makes a new local: they now write the global `h:total!` (the long-run test too). xetal-types `user_functions` expected `u:h_yp : Float -> Float -> Float`; since D216 a decimal exponent makes its base a Float first, so the legs may be Int: `Num a => a -> a -> Float`. Saga step 266.
- 18:49 `chore` Step 264 (one-argument-wording) closed.
- 18:48 `docs` "One argument" said exactly everywhere: a function is built of one-argument functions (currying), and a call is written with at most one argument on its left and exactly one on its right, values side by side being one array. docs/several-arguments.md's opening, lang-choices F1 (wording only; the decision is unchanged), learn-xetal's section (now "Where arguments go", .xtl and .md), idioms (template and generated). Saga step 264.
- 18:23 `chore` Step 263 (arguments-on-the-right) closed.
- 18:23 `docs` docs/all-about-functions.md: a function sits between its arguments, at most one on its left and exactly one on its right; values side by side on one side are one array, never several arguments, so `u:p_ow 2 10` gives `u:p_ow` the base `2 10` and returns a function (`(u:p_ow 2 10)_ 3` is `8 1000`), while `2 u:p_ow 10` is 1024 (section 3). The stages of one function bound to names, `x := u:p_ow`, `y := u:p_ow 2`, `z := u:p_ow 2 10`, `a := 2 u:p_ow 10`: what each holds, its type and its use; `y` and `z` share a type (section 9). Two rows in the errors table; `u:p_ow` in section 7. Examples in demos/functions.xtl; goldens run-functions and functions-errors rebased (new lines only).
- 15:20 `chore` Step 262 (missing-left) closed.
- 15:20 `feat` New lint `missing-left` (suspicious, on by default; step 262): a built-in that takes functions, given its operands and only a right argument where its type expects a left one next. `'f p_ower 1` makes 1 the count and gives a function, which the type checker catches only where the result is used as a number (`t_ally` of it is 1; a line of its own prints `<function>`); so do `'* t_able v`, `'+ '* i_nner v`, and `'+ e_ach v` with a two-argument function. Not reported when the partial application is deliberate: applied at once, bound to a name, or another built-in's operand. In xetal-typed (runs after a successful type check), over Core and the catalog's types; tests/left.rs (11 cases). No finding in this repository's libraries and demos or the 226 sibling files that type-check here. docs/lint.md, docs/all-about-functions.md; golden lint-list rebased (the new row only). demos/functions.xtl allows redundant-lambda on the three lambdas it shows on purpose (the repository's lints-clean test had failed since its first version).
- 13:57 `chore` Step 261 (functions-taking-functions) closed.
- 13:57 `docs` docs/all-about-functions.md, new section 10: how the built-ins that take functions take their arguments, reduce `r_/`, scan `s_\`, each `e_ach`, table `t_able`, inner `i_nner` and power `p_ower`. The quoted function binds first (F8) and what is left of the type decides the call: the left side is data for each (when its function takes two), table and inner, and the count for power. The traps (power with nothing on its left fills the count; leaving off the data is `missing-argument`), the superscript form `n_eg^3 5`, and the rarer forms. Examples added to demos/functions.xtl and the goldens run-functions, functions-errors and functions-shapes (rebased: new lines only).
- 13:03 `chore` Step 260 (all-about-functions) closed.
- 13:03 `docs` docs/all-about-functions.md: how X_eTaL functions take their arguments (one or two in what you write, one in the types; `@` for none, a tuple for three or more), how a line is grouped and how the parser and the type checker know where arguments go, symbols versus named functions, currying and partial application, every lambda form (`@`, `_u`, `_r`, `_l _r`, named parameters, tuple patterns, function parameters), named functions versus functions held in variables, which form to prefer and when, the rare forms, and the errors. Every example runs: demo demos/functions.xtl and goldens run-functions, functions-errors and functions-shapes. Linked from the README and docs/several-arguments.md.
- 09:17 `docs` CHANGES: the step 259 lines in time order.
- 09:17 `chore` Step 259 (read-one-item) closed.
- 09:15 `fix` Reading one item of a stored array costs one item (DS4, E11, step 259): xetal-value's `as_array` and `as_vector` share the array (an `Rc`) instead of copying every item, so `i s_elect v`, `f_irst v` and the other reads no longer cost the length of `v`; a built-in that changes the array takes its own copy, so values are unchanged. DS4's loop (20,000 reads of a 64,000-item vector) 5.41 s to 0.08 s after `a_mend`, 4.91 s to 0.08 s after `g_rade`, 6.45 s to 0.08 s after `m_od` (`r_ange`'s 0.07 s); E11's 3,000 selections from 100,001 items 0.02 s. New test tests/reads.rs (bytes per read flat from 1,000 to 16,000 items); docs/speed.md, D238. Also moved xetal-system's stale file round-trip test to xetal-encoding, where `[]N_GET` and `[]N_PUT` have been since step 240 (it had failed since).

## 2026-12-04

- 16:30 `chore` Step 225 (unique-amend) closed.
- 16:20 `plan` Step 259 (read-one-item) added for DS4 and E11: reading one item copies the whole array (xetal-value's `as_array`), found while measuring step 225.
- 15:45 `fix` A function whose name ends with `!` (`l:s_how!`, an effect, as `p_rint!` is) is generalized again (D237): D235 kept every `!` name monomorphic, so X_eTaL-libraries' Geometry demo `hull.xtl` stopped type-checking (found by the live demo's tests). Only a variable that changes, a `!` name without an underline, stays monomorphic. Spec case effect-function-generalized.
- 15:30 `feat` Arrays with one owner are changed in place (DS3, AL1, step 225, D236): `a_mend` and `c_at` change their left array when nothing else holds it, `x! := x! a_mend (p, v)` and `x! := x! c_at y` change the variable's array where it lies, and a local's last use (found in Core: a function's own names no lambda or lazy argument captures) moves its value instead of sharing it. 32,000 pushes by `c_at` 9.4 s to 0.11 s; 32,000 writes by `a_mend` 13.3 s to 0.08 s on a recursive parameter and 13.1 s to 0.08 s on an `h:` global. Values are unchanged: old versions, aliases and a debugger's journal still see theirs, and a failed write changes nothing. New crate xetal-own (components/step); tests/own.rs (a property test against a model of copying, with and without a journal; bytes per write flat); golden own-repros (the siblings' repros at full size under a time limit); bench/own-*.xtl; docs/speed.md. DS3 and AL1 landed; DS4 (reads) found to copy the whole array, not yet planned.
- 13:40 `fix` A `!` name holding a lambda is no longer generalized (D235): `f! := '{ _r }` then `f! := '{ t_ally _r }` type-checked and `(f!)_ "abc"` gave `3` where Char was promised, and `f! := '{ 2 * _r }` failed only at run time. A variable that changes now has one type, as ML restricts a reference. A name bound once is unchanged: a lambda is generalized, `f := r_ev` is used at one type (lang-choices T6 now says so). Spec cases reject-mutable-lambda-retyped, reject-mutable-lambda-two-uses, lambda-binding-generalized; found from a question in X_eTaL-video.
- 12:55 `chore` Step 240 (file-encodings) closed.
- 12:50 `feat` File encodings (ST7, step 240, D234): `[]N_GETE (file, enc)` and `t []N_PUTE (file, enc)` read and write text in `utf-8` or `latin-1` (Latin-1: a byte a character); writing a character the encoding cannot hold is `error[unencodable]` and writes nothing; another name is `error[bad-encoding]`. `[]N_GET`/`[]N_PUT` stay UTF-8: reading drops a byte-order mark, keeps `\r\n`, and invalid UTF-8 is now `error[bad-text]` naming the byte and how to read it as Latin-1. The store gained bytes (defaulting to UTF-8 text for the browser's and the debuggers' stores); the file built-ins are a new crate, xetal-encoding, and the program's origins another, xetal-program-origin; `Drawing::new` takes its script. Spec cases, goldens encodings-*, the reference, lang-choices ST7, docs/xetal-strings.md and the architecture updated.

## 2026-12-03

- 20:40 `fix` The just goldens (just-eval, just-eval-flags, just-pp, just-run-flags) no longer fail when the release binary is stale: each recipe built it through `_quiet-build`, four cargo builds at once beside the other goldens. The justfile's binary is overridable (`XETAL_JUST_BIN`, and then not built), and scripts/reg.sh sets it to the debug binary the gate already built, as every other golden runs.
- 20:12 `chore` Step 258 (xtln-release) closed; Saga 37 complete.
- 20:11 `release` `.xtln` released (Saga 37 step 8, D233): the reference gathers `[]L_IST`, `[]T_ABLE`, `[]X_GET`, `[]X_PUT` and `[]X_TEXT` in a Data files section, its introduction naming `d_ata<`, `f_ield<` and `xetal data`; `docs/literate/xtln.org` writes a data file with `[]X_PUT` and reads it back with `[]X_TEXT`, `[]X_GET`, `d_ata<` and `[]L_IST` (in the literate index and the README); asks G12 (X_eTaL-games: numbers in data files) and F6 (X_eTaL-fpga: typed, shaped data files) landed, their pages regenerated. The design register gains D232 for step 257 (the commit that should have added it did not) and plan row 7 is marked done. The idiom finder can now write its catalog in `.xtln`.
- 20:02 `docs` docs/functions-mutating-globals.md: a function changes a global only through an `h:` name (M6): the rule, the wrong way (`n!`, a local) and the right way (`h:n!`) side by side, `h:n!` and `n!` as different names (error[bad-binding]), the lints and when each occurs (`global-assigned-in-function`, `shadowed-global`, `global-mutable`), `xetal lint --fix`, and passing state instead of a global. Examples in reg/fixtures/globals/, goldens globals-run, globals-lint, globals-fix. Linked from the README and docs/lint.md.
- 20:02 `fix` `global-assigned-in-function` reports every function that rebinds the same plain global, not only the first (found by the blog's agent: of two functions, a `u:` and an `h:`, both making a local of `m!`, only one was reported); the rename to `h:NAME!` goes with the first finding, so `--fix` renames once. Tests in xetal-lint; golden lint-same-global.
- 18:57 `chore` Step 257 (exit-status) closed.
- 18:57 `feat` `[]E_XIT n`: a program stops with exit status n, 0 to 255 (Saga 37 step 7, ER5, D232; the user asked for statuses other than 0 and 1, as a function). An exit is not an error: it prints nothing of its own and `xetal` exits with n; the REPL and the live demo show `exit n`; it unwinds as an error does, so `[]E_NSURE` cleanups run, but no `[]T_RAP` handler sees it; a status outside 0 to 255 is error[bad-exit]; `[]S_IGNAL` refuses the reserved code `exit`. The spec format gains `== EXIT` (the status, nothing on stderr). Spec cases eval/exit, exit-ensure, exit-trap, exit-zero, reject-exit-status, reject-signal-exit; goldens run-exit and cli-greet-exit (`demos/cli/greet-exit.xtl`: usage on stderr, status 2); a live demo test; the reference entry; docs/try-catch.md.
- 18:55 `refactor` sw-checklist clean again: the shell's word splitting is its own crate, `xetal-words`, and `Catalog` and `Flow` a module of their own (`host.rs`), so `shell.rs` has seven functions; the live demo's local storage store is its own crate, `xetal-webstore`, so `xetal-web` has seven modules; the terminal component's key handling is a `Session` method, so `tui` is under fifty lines. No behavior changed.
- 18:30 `chore` Step 256 (xtln-table) closed.
- 18:30 `feat` `[]T_ABLE` and `[]L_IST` over `.xtln` (Saga 37 step 6, RS2, RS3, XN14 amended, D231): a file named `.xtln` is read by the reader, any other as TOML; a list is a vector of texts, a table an object of objects of texts. Rosetta's `data.toml` converted to `demos/rosetta/data.xtln`, the one database: the stone, the Rust page (through the reader) and the scripts (through the new `xetal data --json`, scripts/rosetta_data.py; `rosetta-run --bless` writes with `[]X_PUT`) read it; `idiom_names` and `language_names` renamed `idiomNames` and `languageNames` (N1). The canonical writer writes glyphs as themselves (control and direction-changing characters and a carriage return refused) and lays out a tuple wider than 72 columns a part per line (the user: "yes to both"). Goldens run-table-xtln, run-table-xtln-errors, xtln-data-json; writer tests; the reference's `[]L_IST` and `[]T_ABLE` with `.xtln` examples; docs/xtln.md, docs/rosetta.md.
- 18:15 `plan` Saga 37: step 7 exit-status added (`[]E_XIT n`, exit with a status; the user, 2026-12-03); xtln-release becomes step 8.
- 16:44 `chore` Merged main (step 255) into the try-catch branch; CHANGES kept in time order.
- 16:35 `docs` docs/try-catch.md: raising errors (`[]S_IGNAL`, `[]P_ANIC`, `[]W_ARN`), catching them with `[]T_RAP` and its answers, cleanup with `[]E_NSURE`, the `t_ry<` macros, and a worked example, `demos/cli/greet.xtl` (and `greet-try.xtl`, the same with the macros): `go` prints Hi, `-h`/`--help` help, any other input usage, never failing; goldens cli-greet, cli-greet-try. Linked from the README.
- 16:17 `docs` CHANGES: step 255's lines in time order.
- 16:16 `chore` Step 255 (xtln-macros) closed.
- 16:15 `feat` `d_ata<`, `f_ield<` and the row macros (Saga 37 step 5, XN10 and XN11 amended, D230). `"d:" d_ata< "settings.xtln"` imports a data file as the library the canonical writer writes from what the reader read: each entry an export (`d:db`), each object field a camel-case leaf (`d:dbPort`, `d:idiomName`), exact types, nothing of the file run. `"port" f_ield< "d:db"` is the export holding a field, an unknown key listing the keys. `k_eepRows<`, `o_rderRows<` and `r_ow<` in System.xtlm apply `r_eplicate` or `s_elect` to each column of a written-out tuple, the left side evaluated once. New crate `xetal-xtln-lib`; spec cases, goldens xtln-macros-*.
- 14:06 `chore` Step 254 (xtln-io) closed.
- 14:06 `fix` The reference's `[]X_PUT` example writes only its own file, so the reference gives the same each run; the spec cases of step 254 cite XN15; docs/status.md regenerated.
- 14:00 `feat` `[]X_GET`, `[]X_PUT` and `[]X_TEXT`: `.xtln` read and written while a program runs (Saga 37 step 4, XN12, XN15, D229). The value's type is fixed where the program is compiled: the type checker records each `[]X_GET` and `[]X_PUT`, refuses one whose type is left open (in a function that takes any type) or holds a box of a tuple, reads a condition (`1 = 1`) as a Bool, and elaboration passes the type to the built-in as text, so an empty example still says Int, Float or Bool (the user's choice, option 1 + 2, over a Char or numeric default). The new crate `xetal-xtln-io` checks the entry's type, shape and field names, with errors naming the file, the entry and what differs; `[]X_PUT` writes the entry canonically, keeping the rest of the file; `[]X_TEXT` gives any entry as its `.xtln` text. Run untyped, the example's value gives the type and an empty array in it is refused. A relative file is found beside the program. Spec cases spec/xtln (four); goldens `xtln-io-read`, `-write`, `-missing`, `-type`, `-field`, `-shape`, `-hostile`, `-untyped`; the reference's three entries. docs/xtln.md, lang-choices XN12 and XN15, design D229, plan, architecture.
- 13:50 `feat` Toward `[]X_GET` and `[]X_PUT` (Saga 37 step 4, in progress): `Ty::parse` reads a type back from the text `xetal type` prints; `xetal-xtln-value` turns a runtime value of a known type back into `.xtln` data (`from_value`), says what an example value tells of its type (`example_ty`, refusing an empty array that hides it) and checks its field names (`same_names`). Tests for each.
- 13:28 `chore` Step 253 (xtln-reader) closed.
- 13:27 `feat` The `.xtln` reader in Rust, `xetal data`, and executable marks for running (Saga 37 step 3, D228). A new component, `xtln`: `xetal-xtln` reads XN6's forms over X_eTaL's own lexer and runs nothing, with limits on size, depth, items and string length and a refusal of control and direction-changing characters (XN14); `xetal-xtln-data` holds the values and the canonical writer (XN5); neither depends on the evaluator and both build for wasm; `xetal-xtln-value` gives the value `xetal run` binds. Property tests: `read (write x)` is `x` over every value kind, no panic on arbitrary or mutated input. `xetal data FILE` shows a data file's entries and values through the reader (`--types`, their types). `scripts/check-xtln.sh` (`just check-xtln`, in the gate) checks the reader agrees with `xetal run` and `xetal type` on the cases and every form the converters write (XN1; new case demos/xtln/cases/forms.xtln). XN13 revised by the user: `xetal run` runs a `.xtl` file, any other only when executable (a `#!` script), an executable `.xtln` or `.xtlm` with a warning; `scripts/check-modes.sh` keeps data files and macro libraries not executable. New goldens: xtln-data, xtln-data-types, xtln-data-hostile, run-not-executable, run-executable-xtln, run-executable-script. Golden just-list rebased on purpose (the new recipe). docs/xtln.md (Security), lang-choices XN13 and XN14, architecture, the help text.
- 11:56 `chore` Step 252 (xtln-convert) closed.
- 11:54 `demo` `.xtln` converters in X_eTaL (Saga 37 step 2, D227): demos/xtln reads JSON, TOML, YAML and `.xtln` into one node table (kind, parent, key, text) and writes each from it, with built-ins only (libraries Tree, Json, Toml, Yaml, Xtln; program roundtrip.xtl). Twelve goldens, `xtln-u01-scalars` to `xtln-u12-null`, show each use case written in all four formats and read back the same; `xtln-settings` reads docs/xtln.md's example written by hand; `xtln-hostile` shows a file holding a quad refused (XN3). Every written `.xtln` type-checks with the expected type. docs/xtln-convert.md says what each format's subset reads and writes and what does not come back. Design amended: one-item vectors as `1 r_eshape 7` (XN6), `## table`, `## dictionary` and `## tree` lines saying how an entry reads back (XN4), and a Security section answering the user (XN13: a `.xtln` file is never run as a program; XN14: the reader's limits, warnings and fuzzing; no safe mode, as the reader runs nothing by construction).
- 11:29 `design` `.xtln`, data in X_eTaL's own notation, designed with the user (Saga 37 step 1, D226): a strict subset of `.xtl` (a data file is a program that gives the same values), no new types (objects, tables and dictionaries are tuple conventions: `("name", value)` pairs, columns, `keys` and `values`; Bool is `1 = 1`), doc comments that add meaning but never values, `d_ata<` at build time, `f_ield<`, `[]X_GET` and `[]X_PUT` at run time. docs/xtln.md (the subset, twelve use cases against JSON, TOML and YAML, dictionaries and table rows weighed, the formats to compare and interoperate with, homoiconicity); lang-choices 9e, XN1 to XN12; Saga 37 replanned in seven steps (251 to 257).
- 10:04 `fix` An empty text the system made keeps the character kind (T9, D225; ask X23 of X_eTaL-libraries, step 250): `0 t_ake []D`, `26 d_rop []A`, `f_ormat` of an empty number vector, an empty argument or line read, and a table's missing cell are Char empties, not the numeric empty. Every text made from a string comes from one constructor, `xetal_value::text`; an array built without a kind takes it from its first item; `c_at` of two empties keeps the one that is not numbers. `e_nlist` and `m_ix` of no boxes are unchanged (a box array does not remember its items' kind). Spec: eval/empty-kind-from-text. Goldens rebased on purpose: run-table and data-path-beside (missing cells now draw as text); just-list (the `warnings` and `toolchain-bump` recipes, missing since #178).

## 2026-12-02

- 19:05 `fix` `just install` removes the installed `xetal` before copying the new one: overwriting it in place left macOS holding the old file's code signature, so the next run was killed ("zsh: killed xetal -h", exit 137). `xetal -h` describes the language again (the doc comment), not the xetal-command crate's Cargo description.
- 18:27 `build` Rust pinned at 1.100.1 in rust-toolchain.toml (with rustfmt, clippy and the wasm32 target; the user), so every machine and agent builds and lints with one version. `just warnings` (scripts/check-warnings.sh) runs the two never-deferred checks, a warning-free `cargo build --all-targets` and `cargo clippy --all-targets --all-features -- -D warnings`, over every component or those named, plus the web build's clippy for wasm32. `just toolchain-bump [VERSION]` (scripts/toolchain-bump.sh), after `rustup update`: the file moves to the installed stable or the version named, rustup installs it, and the warning check runs. docs/toolchain.md says how; README's prerequisites and CLAUDE.md point to it.
- 18:24 `test` xetal-eval: `lambdas::mutable_variables` follows D223 (functions use locals, steps 235 to 237), which it had not been updated for, so it failed on main: a function bumps a global through its prefixed name (`h:c!`, 1 2 2), and a plain `c!` bound in a function is its own local (1 1 0, the global unchanged).
- 18:22 `build` Every component builds and passes clippy with no warning at all on Rust 1.100.1 (the user: no warnings permitted). Rust 1.97 and later warn on an unused workspace dependency and an unused crate dependency, and no toolchain is pinned, so a newer cargo found 284 warnings the sandbox did not see: 282 unused `[workspace.dependencies]` entries removed across the component roots (scripts unchanged; Cargo.lock files drop the dependencies no longer listed), and two dependencies used only by tests moved to `[dev-dependencies]` (xetal-core in xetal-render, xetal-types in xetal-eval). Checked: `cargo build --all-targets` and `cargo clippy --all-targets --all-features -- -D warnings` in all 37 components, clippy of components/web for wasm32, scripts/check-locks.sh, the render and eval tests.
- 18:14 `docs` CLAUDE.md: no compiler or clippy warnings before any commit or push (the user): fast checks before a commit and slow ones nightly, a test failure may be fixed forward, but `cargo build --all-targets` with no warnings and `cargo clippy --all-targets --all-features -- -D warnings` in every component a change touches are never deferred; a warning is fixed, never silenced, and a new Rust release's warnings are fixed first. "Checks: minimal before a commit" amended to match (the slower checks do not gate; these do).
- 17:52 `chore` Step 249 (cli-example) added and closed.
- 17:50 `docs` docs/cli-example.md (the user): a command-line program worked through, `demos/cli/head.xtl` (the first N lines of a file, 10 by default; `-N`, `-h` and `--help`, a usage message; the file required, standard input not read): the shebang and PATH, `[]ARGS`'s rules, the program, how each of its functions works, what it does and its limits. Goldens cli-head-default, -n, -short, -help, -no-file, -missing (fixture reg/fixtures/args/fifteen.txt); linked from docs/terminal.md and the README. In demos/cli/, outside the folders the live demo and the smoke test run, since it needs a file.
- 17:20 `chore` Step 248 (args-quad) closed; the stale cli-script-and-command.err (the old usage error) removed.
- 17:10 `feat` Step 248 (args-quad), QD10: a program reads its arguments as `[]ARGS` (X_eTaL-demos' ask D19, landed). `xetal run FILE ARGS...`, `xetal FILE ARGS...` and a `#!/usr/bin/env xetal` script give the program every word after FILE, verbatim (`-n`, `--name=v`, `--help`, `--` included), each a boxed text; xetal's own options go before FILE (a breaking change for a command that put `--draw` or `--events` after it: the goldens run-events and run-rosetta-* now put them first, with the same output; docs/rosetta.md and the RS4 example too). `[]ARGS` is empty without a file (`-e`, the REPL, the live demo's editor) and reset by every command, so the browser's terminal keeps none from an earlier run; a word that is not UTF-8 stops the run before it starts (error[args], exit 2). xetal-command: `parse` puts a `--` after FILE, found with clap's own option table; `Command::script`; xetal-store keeps the words (`set_args`, `args`); xetal-quad reads them. Tests: spec quad-args and reject-quad-args-bind, xetal-command tests/arguments.rs (6), goldens args-none, -words, -options-first, -script, -flag, -flag-default, -eval, -not-utf8 (fixtures reg/fixtures/args), cli-script-and-command recreated (a subcommand's name after a script is one of its words). docs/reference.md `[]ARGS`, docs/terminal.md "Arguments" with a flag read by its position, the CLI help's examples, the asks ledger.
- 16:50 `design` QD10 (D224, the user; X_eTaL-demos' ask D19): a program reads its arguments as `[]ARGS`, the words after its file as boxed texts (`Box Char`), verbatim, `-x`, `--name=v` and `--` included; xetal's own options go before FILE; empty without a file (`-e`, the REPL, the live demo); a word that is not UTF-8 stops the run. Flag parsing is left to a library. Planned as step 248 (args-quad, docs/plan.md), added to the saga; the asks ledger has D19 planned.
- 16:50 `chore` Step 247 (debug-web-tools) added for the user's list and closed.
- 16:45 `feat` The live demo's debugger, more usable (the user): each button shows its key (Help lists them all, and the views); Restart (Shift-R) starts the program again from its first statement, keeping its breakpoints, watches and tab; Clear above the output (Shift-L) empties it; Source... opens a dialog holding the program being debugged, to edit, Clear and type or paste another, Paste the clipboard's text, or Upload a file, then Debug it (the editor's file is not changed; a program that does not load can be replaced the same way). xetal-webdebug: the page keeps the program beside its session (act.rs `Debugging`), help.rs became dialogs.rs (Help and the source dialog); keys typed in a text area no longer step. ui-check `debug`: the keys shown, Clear, Restart, a program typed in Source and one uploaded (0 failures against a local build; Paste and a breakpoint kept over Restart checked by hand there). docs/debugging.md: the live demo's buttons and keys, Source.
- 16:10 `chore` Step 218 (explore-tui) closed; Saga 45 (the expression explorer) has all four steps done.
- 16:05 `feat` Saga 45 step explore-tui, `xetal explore FILE` (the user): the expression explorer in the terminal, a new component components/exploretui (crate xetal-exploretui) on the editor's panes: the text typed as written beside its rendering, run again when typing pauses (300 ms) within 200000 steps, the last good values kept beside an error; the cursor's expression in focus (marked, with its type, first value and runs), Tab to the values (a list, or the tree with Ctrl-T) where Up and Down choose one and Enter goes to it, Esc quits; `--screen --keys --size` prints the screen after the keys and the pause. Keeping the last good run moved into xetal-explore-tree (`Kept`, `BUDGET`; the live demo's Explore page uses it; test +1). xetal-cli: the terminal commands (edit, debug, explore) in terminal.rs; xetal-command: the Explore command; the shell (the live demo's terminal page) says to use a computer or the Explore button. Goldens explore-screen-start, -values, -tree, -error, -edit, -goto, -quit (fixtures reg/fixtures/explore). docs/exploring.md, linked from the README.
- 15:20 `chore` Step 246 (debug-web-panes) added for the user's report and closed; web Cargo.lock for the debugger's new dependencies.
- 15:15 `fix` The live demo's debugger page (the user's report): its source is drawn rendered (decorated, colored by token, the brackets' rainbow, as the editor's Rendered pane) by default, with As written (as typed, colored) and Expanded a tab away (xetal-webdebug code.rs, from the view model); its panes are the editor's grid with its dividers (xetal-layout: drag to resize the source's width and the output's height, double-click to reset, the same splits the editor keeps), every row sized minmax(0, ...) so a pane scrolls inside itself instead of growing past the screen; the stop's line is scrolled into view and the output kept at its newest line after each step. ui-check `debug` also checks the rendered and colored source, As written, the output on screen at its end, and a divider drag.
- 14:40 `chore` Step 217 (explore-web) closed.
- 14:35 `feat` Saga 45 step explore-web, Explore mode in the live demo (the user): an Explore button (Help's Other views says what it does) opens a page on the file, a new component components/webexplore (crate xetal-webexplore, explore.css): the expression typed in ASCII and shown rendered, run again 300 ms after typing stops within 200000 steps, an error shown above the last good result; hover over or click a part of the rendered text for its value, static type and run count, click a value in the list to mark its expression, Tree for the tree's SVG (a click on a node selects it). xetal-web: Pages.exploring, the page chosen in keys.rs `other_page` (app.rs stays within its limits). ui-check `explore` (scripts/ui-check.py, in the X_eTaL site's checks), run here against a local build with help, debug and libdev: 0 failures.
- 13:40 `feat` explore-web groundwork: xetal-explore-tree finds the node at a place in the text (`innermost`), by its span (`at_span`) and lists them all in order (`nodes`); its SVG puts each node's texts in a group naming its span (`data-start`, `data-end`), so a page can tell which node a click is on (goldens reblessed: the added groups only). xetal-view's token class names are public (`css`). Tests: tree.rs (+2).
- 13:17 `feat` Saga 45 step explore-tree, the expression explorer's tree (the user): a new crate, components/explore/crates/xetal-explore-tree: `tree(name, src, budget)` builds each statement's tree from the surface syntax, where trains keep their shape (an application's function above its arguments; a fork's middle above its outer two, a hook when the left is `i_d`, an atop's first above its second; a lambda above its body, also as a derived function's operand; a binding, a guard, a tuple), each node with the value, run count and static type the explorer found where it is written; `text` lays it out as an outline with value and type columns for a terminal, `svg` as a tree drawn top down. The checker records every node's type when asked (`xetal_types::node_types`, shown with its classes), and `explore`'s nodes carry it (`static_type`). Tests first: tests/tree.rs (9, with text and SVG goldens in tests/golden), explore.rs (+1).
- 11:30 `chore` Step 215 (explore-core) closed; step 245, a duplicate of it added by mistake, closed as such.
- 11:30 `feat` Saga 45 step explore-core, the expression explorer's core (the user): a new component, components/explore (crate xetal-explore): `explore(name, src, budget)` gives each subexpression written in the program's file (its byte range, text and parent; library code left out, a macro's expansion mapped back to its call) with its first value as the debugger summarizes one, its type and shape at run time and how many times it ran, from one run of the steppable evaluator within a step budget; and the run's output, its error and whether it finished. A lazy range is shown as the array it stands for, up to 100000 items. Tests first (tests/explore.rs, 8). Not shown anywhere yet: the tree view, the live demo's Explore mode and `xetal explore` are the next steps.
- 07:32 `feat` The live demo's footer lists every X_eTaL repository (the user): its Repository link is now Repositories, a dialog (a browser popover: Escape or a click outside closes it) with a scrolling table of the 19 repositories in four groups, what each is, and links to its code and its live demos, on the editor and the Rosetta page, light or dark, stacked on a phone. The list is data, components/web/crates/xetal-chrome/src/repos.tsv (owner, name, group, description; the links are made from the first two), tested (tests/repos.rs) and checked nightly (ui-check `repos`). The Rosetta page's keys are left to the page while a dialog is open, so Escape closes it there too. check-pages: the web and Rosetta parts also watch .tsv files, and the Rosetta part its stylesheets (a CSS-only change did not mark it stale). Also: a test line in xetal-report left unformatted by the M6 work, formatted.

## 2026-12-01

- 08:28 `chore` Step 237 (locals-in-functions) closed.
- 08:25 `feat` M6 step 237, functions use locals (breaking; the user, 2026-11-28; D223): a plain name bound in a function is the function's own, a `!` one too, so `acc! := 0` in a function declares a local beside a global `acc!`; a function changes a global only through a prefixed name (`h:acc!`, `l:acc!`). Lowering: a `!` name's `:=` in a function assigns only when that function or one around it binds it (strand.rs `assigns`). Spec cases local-beside-global, local-before-and-after-global, local-in-inner-function; mutation, trap-retry, code-body and retry-halt-continue now keep their counters as `h:` globals (TYPE listings reblessed: a file's `h:` variable is not listed). The `r_etry<` and `[]R_ETRY` examples count with `h:n!`; learn-xetal shows a function's own `count!` and a function changing `h:total!` (learn-xetal golden reblessed: four new lines). global-assigned-in-function now reports a function making a local from a global of the same name (`n! := n! + x`), the old meaning's lost write, with the same h: fix; shadowed-global keeps a fresh local beside a global (lint-list reblessed: its summary). A breaking notice in docs/asks.toml.
- 08:16 `chore` Steps 235 (global-assigned-lint) and 236 (global-lints) closed.
- 08:12 `feat` M6 steps 235 and 236, the lints for globals, in a new crate xetal-globals (core): global-assigned-in-function (correctness, warn: a plain top-level `!` variable a function assigns; fix: rename it h:NAME! everywhere), global-mutable (style, warn: each top-level `!` variable, once; `# lint: allow global-mutable` where a global is the point; tour, keys and user-macros allow it) and shadowed-global (style, warn: a parameter or local named like a top-level `!` variable; values that never change are not reported, which keeps ordinary lexical shadowing quiet). Also: a function body's last binding is read back where its name is written, so a rename reaches it (Program::renamed gave up on `{ x -> n! := n! + x }`); the DAP fixture's global is h:total!. Counted over every sibling: one plain global changed in a function (X_eTaL-FBP audit/a6-mutable-trace.xtl). Goldens rebased on purpose: lint-list, lint-style, lint-deny, lint-pedantic, lint-directives, lint-allow-lint-over-group (the new global-mutable finding on their fixture's Count!), run-echo-tour and run-user-macros (the new directive lines).

## 2026-11-29

- 16:27 `fix` The live demo's library view names a saved library of the other kind and the same name, which u_se< loads with the one being written, and removes it on request (the user: the view opened on misdefined-macro and Run seemed to do nothing). The page before this fix saved a macro library as Twice.xtl when the kind was switched; that file stayed in the browser's storage and broke `"n:" u_se< "Twice"`. A new crate, xetal-saved (components/libdev), holds the storage key prefix (xetal-web now uses it), the other kind's file name, the stray test and the removal; the nightly UI check saves such a Twice.xtl first and expects the note and a clean check after Remove.
- 16:14 `build` The phone screenshot uses the Chrome live-screenshot.sh found (passed as CHROME; the macOS Google Chrome when run alone), so `just publish` works on Linux, where it stopped on the hard-coded macOS path.
- 15:59 `docs` The asks ledger agrees with every sibling: 19 asks filed and never entered are added (X_eTaL-demos D22; X_eTaL-extensions E9-E14; X_eTaL-gpu GPU9-GPU13; X_eTaL-fpga F11-F15; X_eTaL-data-structures DS4; X_eTaL-algorithms AL3), with their state here (F11 landed by D164, E14 by the Value::Range notice, F15 partly landed, E9 and E10 landed as the sibling re-checked; AL3, DS4 and E11 re-checked still open); `asks.py --siblings` counts the table with a Status column, not the first table (data-structures and algorithms put their list of what they do not ask for first).
- 15:56 `chore` Step 244 (libdev-drafts-run) added and closed; step 242 (display-width) closed as decided with the user (frames measure width, character-matrix columns are not realigned); lang-choices section 15 and docs/xetal-strings.md record it.
- 15:56 `fix` The live demo's library view keeps one draft per kind and runs the program (the user): switching from macros (.xtlm) to functions (.xtl) renamed the macro library `Twice.xtl` with its macro text, so the program failed with misdefined-macro; now each kind has its own library and program (functions start as Means.xtl) and switching back restores the other as edited. Run and a Boxed checkbox in the Program pane's heading show the program's output below in place of its types (back to types on any edit). xetal-libdev's Drafts (test switching_kind_keeps_one_draft_per_kind); the nightly UI check follows.
- 15:27 `test` Display width pinned, column realignment not done (step 242 tried): `d_isplay` already measures text by its terminal width (xetal-grid uses unicode-width), so frames line up around ideographs, emoji and combining accents; spec display-width pins it. Padding each column of a character matrix by width was tried and reverted: it shifts any matrix that holds lines of text already laid out, `d_isplay`'s own result among them. docs/xetal-strings.md and section 15 say so; step 242 stays open for that decision.
- 15:24 `chore` Step 239 (uchar-any-code-point) closed.
- 15:24 `feat` `[]U_CHAR` takes any Unicode scalar value (step 239, QD7 as amended, D221; ask X16 landed): 0 to 1114111 without the surrogates, so it reads `[]U_CS` backward for every character and Latin-1 bytes decode by it alone; a negative code, a surrogate or a code past U+10FFFF is `error[domain]`. Spec: uchar-any-code-point, reject-uchar-surrogate, reject-uchar-beyond-unicode (reject-uchar-beyond-ascii removed, reject-u-char-range now a negative code); the crate test checks the new boundaries. Reference entry, the strings page and the ledger updated.
- 15:21 `docs` docs/chronology.md is ASCII again (arrows, dashes and curly quotes written as ->, --, - and "), so it passes sw-markdown-checker; it had failed since step 203.
- 15:21 `docs` The asks ledger catches up: three breaking-change notices that were never listed (`Value::Range` for Rust code matching on Value, step 202; MC31's `## uses: parsed` for a macro reading a notation, step 110; `xetal expand` reflowing long lines, step 107), each found by a sibling moving its pin; X_eTaL-video (V1-V3) and X_eTaL-FBP (FBP1-FBP3) join the ledger and `asks.py`'s repositories; X_eTaL-libraries' X19-X22 added (all landed); X15 marked landed (a macro's rejection is located at file:line:col); GPU14 (gpu's G14) landed. FBP1 (records and sums) is declined by D213.
- 15:18 `fix` `xetal render --raw` reads back the quad (U+2395) that `xetal render` draws for the system namespace: `[]N_GET` drawn and read back gave `error[not-decorated]`; it is `[]N_GET` again (a value quad too, `[]A`). Test: the_quad_reads_back_as_the_system_namespace.
- 15:16 `fix` `xetal lint --fix` keeps a rename when an imported library has a local of the same name (ask G14, X_eTaL-gpu): the rename's edits in the library's own text made the whole fix unsure, so it was dropped with "fixed 0"; they are now left out (the library is not rewritten and cannot refer to the program's names) and the program's edits are made. Seen in X_eTaL-gpu and X_eTaL-libraries (files importing RayTrace). Test: a_rename_keeps_the_programs_edits_when_a_library_has_the_name_too; docs/lint.md.
- 14:17 `chore` Step 241 (glyphs) added and closed; steps 242 (display-width) and 243 (nfc-literals) added, pending.
- 14:17 `feat` Glyphs (ST8, D222; the user): `g_lyphs t` splits a text into Unicode extended grapheme clusters (UAX 29), one box per glyph, so `t_ally g_lyphs t` counts what a person sees (cafe 4 however the accent is typed; a skin-toned thumbs up, a family, a flag 1 each) while characters stay code points; `e_nlist` joins glyphs back. unicode-segmentation 1.13.3, already in the cli and web builds, joins the eval component; every component lock updated. The assembling built-ins' dispatch moves into xetal-assemble (calls.rs) and `f_irst`'s retrieval message into cells.rs, so xetal-struct passes sw-checklist again. Spec: glyphs, reject-glyphs-number, reject-glyphs-matrix. Reference entry; docs/xetal-strings.md gains the glyph table.
- 14:06 `chore` Steps 239 (uchar-any-code-point) and 240 (file-encodings) added, pending: D221's implementation.
- 14:06 `design` One text model, encodings at the edges (ST6, ST7, QD7 amended, D221; the user): no byte type and no encoded string type; binary data decoded at the edge as X_eTaL-extensions' audio, image and digest do; text files UTF-8 by default, an encoding may be named (UTF-8 and Latin-1 first, UTF-16 when needed), an unencodable character an error on writing, a UTF-8 byte-order mark stripped on reading, `\r\n` kept; other encodings in a text extension; `[]U_CHAR` for any code point (ask X16). docs/xetal-strings.md gains the decisions; section 15 keeps graphemes, normalization, display width, bytes as Int vectors and compact storage open.
- 14:01 `docs` docs/xetal-strings.md says what `[]N_GET` and `[]N_PUT` do with encodings today: UTF-8 only, no encoding argument (a Latin-1 file is refused), a byte-order mark kept as `U+FEFF`, `\r\n` kept as two characters; an encoding argument joins the open questions.
- 14:00 `docs` docs/text.md becomes docs/xetal-strings.md (the user): definitions of byte, encoding, code point, character (exactly one code point), glyph and string; how a string is stored (an array of 32-byte values, one per character, ASCII or not; UTF-8 only at file and source edges; no byte is visible to a program); why X_eTaL has none of Rust's indexing problems (decoded once into fixed-size items: constant-time `t_ally` and indexing, no byte offsets, no invalid results) and what it trades for that; a compact in-memory form joins the open questions.
- 13:59 `docs` What a character is (docs/text.md): a Unicode scalar value (code point), never a byte and not always a glyph; what that guarantees (constant-time `t_ally` and indexing, no operation can break an encoding), where an operation splits a glyph (combining marks, joined emoji, flags), no normalization, code-point order, `[]U_CHAR` 0 to 127, UTF-8 file I/O, display width; a comparison with APL, BQN, Python, Rust, Go, Julia, Java, Swift and C. Spec cases pin it (text-code-points, text-split-glyphs, reject-uchar-beyond-ascii). ST2 points to the page, the open questions join section 15, `t_ally`'s reference says it counts code points.
- 12:06 `fix` `f_irst` of an empty array says it has no first item to retrieve (A11): it gave the construction message, "no item to use (and no fill)", and the fill help line, though retrieval never uses fill. Spec: reject-empty-first reworded, reject-first-empty-text new (`f_irst ""`).
- 12:03 `design` Fill is constructed, never extracted (A11, D220; the user): fill is a property of an array's element type, so `t_ake`, `r_eshape` and `m_ix` may manufacture it while `f_irst` and `s_elect` only retrieve (`f_irst ""` stays `error[empty]`, `1 s_elect ""` `error[index]`); A11 gives the examples and the comparison with APL2, J, Scheme, Rust and Python; B10's amendment points to it.
- 09:40 `chore` Step 238 (empty-text-fill) added and closed.
- 09:40 `feat` An empty text pads (B10 amended, D219; the user; X_eTaL-libraries' Strings): `3 t_ake ""` and `2 3 r_eshape ""` give spaces, since an empty array keeps its kind at run time (T9); an empty array of numbers stays `error[empty]` (its kind does not record Int, Float or Bool), now with a help line saying so and how to join a fill first; `f_irst` unchanged. Spec: eval/empty-fill-text, reject-empty-take-number; two rejections gain the help line. Reference (`t_ake`), status regenerated.
- 09:35 `fix` The asks ledger's repros for X1, M1 and E2 use `x:t_est<`: they still called `x:c_heck<`, renamed in step 198 (MC34), so `scripts/asks.py --check` failed on three landed asks; it passes again.
- 09:25 `docs` Live demo screenshot retaken (after the X2 merge).
- 09:22 `chore` Merge pr/apl2-without-enlist (the cloud lane's ask X2: without and enlist, steps 204 and 205).
- 09:22 `docs` Live demo screenshots retaken (step 229).
- 09:18 `chore` Steps 204 (apl2-without) and 205 (apl2-enlist) closed.
- 09:17 `feat` Without and enlist (steps 204, 205, B22, B23, D218; asks X_eTaL-FBP X2, G15's raze): `x w_ithout y` keeps the major cells of x not among y's cells, in x's order, duplicates kept, y read as `i_ndexOf` reads it (the hashed membership of `m_ember?` for items; a cell of another length is `error[shape-mismatch]`); `e_nlist v` joins every box's raveled items into one vector, keeping the boxes' kind when they are all empty (no boxes: an empty number vector, as `m_ix`). The two open points decided with the user. Spec: eval/without, eval/enlist, reject-without-shape, reject-enlist-plain; xetal-search tests (compared path, cells of no items, a long vector). Reference entries; ledger, status regenerated.
- 08:22 `chore` Step 229 (libdev-layout) closed.
- 08:20 `feat` The live demo's library development view (step 229, Saga 47; the user): Library on the toolbar opens five panes in two splits the dividers move (xetal-layout): the library's text typed and rendered, the program using it typed and rendered under it, and the program's types below; the bar names the library (marked unless a capital, then letters and digits) and its kind (macros, `Name.xtlm`, or functions, `Name.xtl`); it starts from a small library of each kind (Twice, Means) and a program importing it, and the library is kept in the browser's store under its file's name as typed so `u_se<` finds it. New component libdev (crate xetal-libdev, tests of the names, kinds and starts). Help gains a section on the other views (Terminal, Debug, Library), which also brings xetal-chrome's `editing` back under 50 lines. A nightly UI check (libdev).

## 2026-11-28

- 20:30 `design` Functions use locals; globals are the exception (M6; the user): a plain name bound in a function will be its own local, `!` ones too, and a function changes a global only through a prefixed name (`h:`, `l:`); lints `global-mutable` and `shadowed-global` discourage globals; the move in three steps (235 global-assigned-in-function with a fix to `h:`, 236 the lints, 237 the flip).
- 20:23 `chore` Step 234 (prefixed-locals) closed.
- 20:23 `fix` A prefixed name never becomes a local (step 234, PN4; the user): inside a function, `h:y! := x` or a library's `l:zz! := x` with no top-level definition was a new local (step 228 let it through); now `error[bad-binding]` naming the top level; a prefixed constant in a function says it is bound once at the top level; a macro's fresh names stay locals. Spec cases reject-prefixed-local, prefixed-global-assigned.
- 20:15 `chore` Step 232 (underline-first) closed.
- 20:15 `feat` A function name's underline goes on its first letter (step 232, N2, D217; the user, from X_eTaL-video's finding): the lint `underline-not-first` (style, warn) with a fix moving the underline to the first letter everywhere (`step_` to `s_tep`); `ok_` renamed `o_k` in lib/Combinators.xtlm and docs/spatial-poc; a notice to X_eTaL-libraries (18 names) and sw-fun/evolving-game (13); the lexer error is step 233. lint-list rebased on purpose.
- 20:15 `fix` lib/System.xtlm's `h:c_opy` guards compare their Int mask (`0 != i s_elect h`): `int-condition` had failed xetal-linter's repository test since step 198.
- 19:18 `chore` Step 182 (debug-web) closed.
- 19:18 `feat` The live demo's debugger page (step 182, Saga 43): Debug opens `xetal debug`'s session on the page (new component webdebug, crate xetal-webdebug): Continue, Over, In, Out, Back and Reverse as buttons and keys, breakpoints by a click in the margin, the stack, variables, watches (a box), breakpoints, the output, and the array viewer drawn as SVG (grid, slices, cubes, colors by magnitude); an Expanded tab for macro calls; Help. xetal-debugtui's session starts from text with the store as it is (the browser's). The live demo's `app` is back under 50 lines (a Pages hook). A nightly UI check (debug): breakpoint, continue, a variable, a watch, the viewer, step back, leave. docs/debugging.md.
- 18:20 `fix` Fix forward of the superscript promotion: xetal-core's two Core tests moved on purpose (`(a + b)^0.5` is now the Core of `(f_loat (a + b)) ^ 0.5`, `x^-1` of `(f_loat x) ^ -1.0`), and the power's lowering is a method of its own (sw-checklist's 50 lines).
- 18:05 `fix` An Int raised to a decimal or negative superscript gives a Float, as D-4 says (D216; the user, from the blog's finding): `x := 4` then `x^0.5` is `2.0` and `x^-1` is `0.25`, where they were `type-mismatch` (only a literal base worked); the base is made a Float in Core (`(f_loat x) ^ 0.5`); `x^2` stays Int, the spaced `x ^ y` and `x + 0.5` are unchanged (T5). Spec cases power-int-base-promotes, power-promote-core, power-promote-core-spelled.
- 17:12 `plan` Saga 47 (library development in the live demo, steps 229 to 231) moved up to follow step 182 (the user).
- 17:11 `plan` Saga 47, library development in the live demo (the user): a library's name and text (macros or functions) and a program using it, each as typed and rendered, the types or notebook output below, in five resizable panes; the library in the store as typed, its errors in its own pane, the expansion as a tab; steps 229 to 231 at the end of the queue.
- 17:00 `chore` Step 228 (library-globals) closed.
- 17:00 `fix` A library's globals work, and only the library writes them (step 228, PN4, D215; the user): `l:acc! := 0` kept its `!` (it was never defined as `a:acc!`), its own functions assign it (`l:acc! := l:acc! + n`), a program reads it as `a:acc!`, and binding or assigning an imported name in a program is `error[imported-name]`. Goldens library-globals and reject-imported-name.
- 16:08 `fix` The several-axes error names transpose too (X_eTaL-video): "several axes mean something only for rotate, transpose, reduce and scan", since `o_\_23 B` takes two axes; reject-axis-several's message moved on purpose.
- 16:08 `fix` A power on a symbol or a lambda says what to write (the user): `'+^4` explained that a power repeats a one-argument function and `+` takes two, where it suggested `n '+ p_ower x`, which does not type; `'{ ... }^4` now names `p_ower` or a named function with a power instead of a generic exponent error. Spec cases reject-power-on-symbol, reject-power-on-lambda; reject-old-derivation's message moved on purpose.
- 15:44 `chore` Step 181 (debug-tui) closed.
- 15:44 `feat` `xetal debug FILE`, the terminal debugger (step 181, Saga 43): the source as written, rendered or expanded with the stop and breakpoints in its margin, the stack, variables, watches, breakpoints, the output or the array viewer; F5 continue, F10 over, F11 in, Shift-F11 out, Shift-F5 back, `r` reverse, F9 a breakpoint (and letters for terminals that keep F keys), `w` a watch, `v` the viewer; `--seed`, `--input`, and `--screen --keys --size` dumps. New component debugtui (crate xetal-debugtui, a host-free state machine); key names gain `<S-F5>`; xetal-panes' `source_lines`. Goldens debug-screen-entry, -call, -viewer, -back, -expanded, -rendered; crate tests; docs/debugging.md, README.
- 15:24 `chore` Step 227 (code-strings-parse) closed.
- 15:24 `fix` A code string's inside parses wherever it stands (step 227, ST5, D214; the user, from X_eTaL-video's finding): `x := c"1 + (2"` is now `error[unclosed]` inside the string, where only the lexing was checked outside a macro's argument; a pipeline's text is left to its macro. Spec cases reject-code-value-unclosed, reject-code-value-arrow, code-value-parses; no file with a code string here or in the peer repositories (291, sw-fun/evolving-game included) changes result; docs/code-strings.md made consistent.
- 12:58 `design` The types stop at scalars, arrays and tuples (TU13, D213; the user): no records, structs, sums, recursive or user-declared types; Saga 29 (algebraic data) retired, TU12's record syntax stays an error, Color and Key stay built-in. X_eTaL-data-structures and X_eTaL-algorithms join the asks ledger: recursive types (DS1) declined, `a_mend` (DS2) landed, an array with one owner amended and appended in place (DS3, AL1; step 225) and calls in tail position in constant stack (AL2; step 226) planned.
- 11:37 `chore` Step 180 (debug-views) closed.
- 11:37 `feat` The array viewer (step 180, Saga 43): crate xetal-arrayview (host-free) draws an array as a 2D grid through a window that pages and pans, a rank-3 array's slices side by side, or a block of cubes with one slice highlighted, as text and SVG, colored by magnitude on request, higher ranks by fixing leading axes; the debugger's `visualize`, the DAP request `xetal/visualize` (the SVG written to a file on request) and a VS Code panel (X_eTaL: Visualize Array). Text and SVG goldens in xetal-arrayview/tests/golden; docs/debugging.md.
- 11:14 `chore` Step 178 (debug-expansion) closed.
- 11:14 `feat` Debugging expanded code (step 178, Saga 43): a file's macro expansion is a source of its own, `FILE (expanded)`, with stops and breakpoints there; a stop inside a call is placed at its expansion line and at the call (xetal-sources `expansion`, `in_expansion`); the DAP adapter shows it as a source by reference and answers `source`; a watch may read a variable such as `it!` (effects judged by tokens). Tests: a pipeline macro stopping at each stage with its value, a breakpoint in the expansion, an Equations call stepped inside its expansion, the adapter's frame and source; docs/debugging.md.

## 2026-11-27

- 17:18 `chore` Step 194 (terminal-pane-crate) closed.
- 17:18 `feat` The terminal pane as a crate a page can take (step 194; X_eTaL-games' ask G23): `xetal-terminal`, its `Terminal` component (a program, its files, a seed, restart) and `terminal.css` scoped to `.xetal-terminal`; the live demo's output pane is drawn by it (no second pane); a click on a picture while a program waits for an event is `click X Y` in the picture's pixels; `transcript` gives the pane as text, with tests; docs/terminal.md says how a page uses it.

## 2026-11-26

- 18:39 `chore` Step 213 (domino-format-decide) closed.
- 18:39 `design` Domino and dyadic format decided (step 213, D212; the user, as recommended): `i_nverse m` and `b s_olve a`, least squares when a is tall, built in for accuracy (B31, step 223); `wd f_ixed v`, width and decimals, a negative decimal count for scientific notation, `*` when a number does not fit (B32, step 224).

## 2026-11-25

- 20:52 `plan` Saga 46, the desktop app (the user): the live demo in its own window (wry and tao, Rust only), the computer's files in place of the browser's storage; steps 220 to 222 at the end of the queue.
- 19:19 `docs` The live demo's screenshot retaken after publishing.
- 18:39 `chore` Step 202 (lazy-range) closed.
- 18:39 `feat` A range kept as a progression (step 202, D211; the user): `r_ange` and `o_ffsets` give start, step and count, kept through take, drop, reverse, an Int shift or scale, count, shape, first, sum, select, membership and index, so `-5 t_ake r_ange 1000000000` runs in a few megabytes where it was `too-large`; anything else makes the items, `too-large` past the limit as before. New crates xetal-progression and xetal-range; a property test checks each kept operation against the built-in on the items; spec cases range-kept, reject-range-too-large, reject-range-shown-too-large; no spec case or golden changed.

## 2026-11-24

- 11:18 `design` `r_ankOf v`, the number of an array's axes (B30, the user), a built-in beside `d_epth`; step 219.
- 09:31 `plan` A hint for a one-argument built-in written with two (step 214: `1 2 r_avel 3 4` should point at `c_at`), and Saga 45, the expression explorer (the user): typed as written, shown rendered, run again after each edit, subexpressions and their values highlighted, a tree view of trains; in this repository as components/explore, the live demo first (steps 215 to 218).
- 09:17 `build` Two scripts for studying a video (the user): `scripts/video-text.sh` fetches its description, chapters, details and English captions (as timestamped text) without the video; `scripts/video-get.sh` downloads it (at most 1080p) and extracts frames with ffmpeg, every N seconds or at scene changes, optionally for a part only, named by time. Both write to work/video/<id>/ and need yt-dlp.
- 09:09 `chore` Step 201 (apl2-decisions) closed.
- 09:09 `design` APL2's missing primitives and two train shapes decided (step 201, D210; the user): `w_ithout`, `e_nlist`, `f_ind`, `g_radeDown`, `d_eal!`, `p_ick`, `d_epth` (B22 to B28), what is left out and why (B29), a value in a fork's left slot (TR5) and a one-element train as selfie and commute (TR6). Steps 204 to 212 implement them; step 213 decides domino and dyadic format with the user.

## 2026-11-23

- 21:54 `plan` Two train shapes join step 201 (the user): a constant in a fork's left slot, and a one-element train as selfie and commute (`[F] x` is `x F x`, `x [F] y` is `y F x`); the brainstorm, with the spellings set aside (`s_elfie`, `r_eflex`, `:)`, `:~`, `:s_`), in docs/combinators-macros-and-trains.md.
- 21:45 `docs` The live demo's screenshot retaken after publishing.
- 21:35 `chore` Step 203 (primes-train) closed.
- 21:33 `demo` The primes demo gains the train form of APL's PRIMES (the user): `[[[{ 2 = '+ r_/_2 0 = _r } [i_d 'm_od t_able i_d]] r_eplicate i_d] r_ange]`, a fork for the remainder table, a hook with `r_eplicate` and an atop with `r_ange`; golden run-classics-primes rebased on purpose (one more line). Step 203 added.

## 2026-11-21

- 10:40 `docs` The live demo's screenshot retaken after publishing.
- 10:05 `chore` Step 198 (assert-check) closed.
- 10:00 `feat` `c_heck<` reports and goes on, `a_ssert<` stops (MC34, step 198, D209; the user): the reporting macro renamed, and `a_ssert<` now stops with `error[assertion]` as Rust's `assert!` does; `xetal migrate` rewrites old `a_ssert<` to `c_heck<`; the Macros library's `c_heck<` is now `t_est<`. Spec cases check, assert, assert-fails, reject-check-at; golden names-migrate-assert; seven goldens rebased on purpose (the renames); errors.md regenerated; a breaking notice for the siblings (X_eTaL-games has 68 uses).

## 2026-11-19

- 14:50 `plan` APL2's missing primitives to decide in one step (step 201, apl2-decisions): without, enlist, find, grade down, deal, pick, depth proposed; domino and dyadic format to weigh; what is left out on purpose and why.
- 14:35 `chore` Step 196 (data-paths) closed.
- 14:30 `feat` Data files beside the program (QD9, step 196, D208; X_eTaL-games' ask G13): `[]T_ABLE` and `[]L_IST` find a relative path beside the file that names it, so a program reads its data from any directory; the Rosetta stone and the table fixture name their data from their own folders. New golden data-path-beside; a breaking notice for the siblings.
- 13:25 `chore` Step 171 (macro-alias) closed.
- 13:20 `feat` A macro names its own library as `m:` (MC33, step 171, D207; asks M11, X14): the text a library macro gives has `m:` written as the alias its caller imported the library under, so a `.xtlm` can call its own `.xtl` half whatever the alias; strings keep `m:`. New golden macro-alias; the README says how.
- 12:20 `chore` Step 200 (unreachable-macro) closed.
- 12:15 `feat` `@ u_nreachable< @` (MC35, step 200, D206; the user): a system macro for a branch that cannot be reached, typed Never, stopping with `error[unreachable]: entered unreachable code` and the message, if any. Spec cases unreachable, unreachable-reached, unreachable-bare; the goldens doc-site-system and system-library-types rebased on purpose; the README lists it.
- 11:45 `chore` Step 199 (never-type) closed.
- 11:40 `feat` The `Never` type (T11, step 199, D205; the user): `[]P_ANIC` and `[]S_IGNAL` give Never, a function that only stops (or loops with no way out) is shown returning Never (`u:f_ail : Char -> Never`), and a Never branch fits beside any other. Spec cases never and never-stops; the reference entries.
- 10:45 `design` `@ u_nreachable< @` decided (MC35, the user): a system macro typed Never for a branch that cannot be reached; step 200 (unreachable-macro), after the Never type. Steps reordered: 199 (never-type) next.
- 10:35 `chore` Step 197 (truthy-default) closed.
- 10:30 `feat` A function returning a comparison used as a number returns Int (T10, step 197, D204; X_eTaL-libraries' ask X17): Bits' `a_nd` is `Int -> Int -> Int`; a plain condition stays open. A breaking notice for the siblings. Spec case comparison-result-defaults. The type-svg golden rebased on purpose (step 150's three scale names).
- 09:45 `chore` Step 150 (asks-grid-numbers) closed.
- 09:40 `feat` Numbers on a grid (QD8, step 150, D203; X_eTaL-games' ask G2): `s []N_GRID m` draws a board with each cell filled from a color scale and its number written in readable ink; a new enumerated type `Scale` (`[]S_CALE`, named `v:GRAY`, `v:HEAT`, `v:DIVERGING` in the Svg library). Spec cases number-grid, reject-number-grid-chars, reject-scale-range; reference entries.

## 2026-11-18

- 09:25 `docs` The live demo's screenshot retaken after publishing.
- 09:10 `design` Two asks from the user planned: MC34, `c_heck<` reports and goes on (MC27's macro renamed) and `a_ssert<` stops as Rust's `assert!` does, with `xetal migrate` rewriting old uses (step 198, a breaking change; X_eTaL-games has 68 uses); T11, a `Never` type, inferred (step 199). The plan's open question on `a_ssert<` resolved.
- 09:00 `chore` Step 172 (n-wise-reduce) closed.

## 2026-11-17

- 20:40 `feat` N-wise reduction (B21, step 172, D202; ask M20): `n 'f n_wise v` reduces every window of n cells, so `2 '- n_wise v` gives the differences and `3 '+ n_wise v` moving sums; a negative n reverses each window. New crate xetal-window. Spec cases n-wise and reject-n-wise-length; the reference entry; an idioms row.
- 20:00 `chore` Step 148 (asks-row-grade) closed.
- 19:55 `feat` The rank form (A10, step 148, D201; asks D13, M4): `k 'f r_ank x` applies f to each rank-k cell and mixes the results, so `1 'g_rade r_ank M` grades each row. Spec cases rank and reject-rank-count; the reference entry.
- 19:25 `chore` Step 147 (asks-mix) closed.
- 19:20 `feat` Mix (A9, step 147, D200; asks D6, M10, G15): `m_ix` turns an array of boxes into one array, raising and padding the items, so `m_ix '{ r_ange _r } m_ap 1 2 3` is a 3 by 3 matrix. Spec cases mix and reject-mix-unboxed; the reference entry.
- 18:55 `chore` Step 149 (asks-amend) closed.
- 18:50 `feat` Amend (A8, step 149, D199; X_eTaL-games' ask G3): `s a_mend (p, v)` gives s with its cells at positions p replaced by v's, one each or one for all, along any axis with a subscript (`M a_mend_2 (3, 0 0)`); a built-in signature may name a tuple type. Spec cases amend, reject-amend-index and reject-amend-count; the reference entry.
- 18:15 `chore` Step 146 (asks-decisions) closed.
- 18:10 `design` The siblings' open asks decided (step 146, D198): amend (A8), mix (A9), rank (A10), n-wise reduction (B21), numbers on a grid with a typed scale (QD8), data paths relative to the file (QD9, breaking), a macro naming its library by the importer's alias (MC33), a comparison's result defaulting to Int at a top-level definition (T10, breaking); steps 196 (data-paths) and 197 (truthy-default) added. scripts/asks.py also writes `docs/<repo>-asks.md` for each sibling: its breaking changes first (three earlier notices now marked breaking with their commit and fix), the notices, its landed asks, what waits here, what was declined.
- 17:25 `docs` The live demo's screenshot retaken after publishing.
- 15:45 `chore` Step 195 (member-hashed) closed.
- 15:40 `fix` `m_ember?` hashes (X_eTaL-games' ask G10, step 195): when both sides hold only numbers and characters each item gets a key equal exactly when `=` says so, so 207360 items against 20000 take 0.09 s instead of 8.4 s; boxes, tuples, NaN and Floats beside Ints beyond 2^53 keep the comparison loop. tests/member.rs checks it against `=` on mixed items. Also the Help item on the terminal reworded to two lines (sw-checklist: `editing` is back to 50 lines).
- 15:05 `docs` The live demo's screenshot retaken with the pages.
- 14:45 `chore` Step 125 (terminal-release) closed.
- 14:40 `docs` The terminal released (Saga 25, step 125): docs/terminal.md (reading lines, keys and events; colors and placed text; `xetal_play::Interactive` for a page of one's own), linked from the README; Help names `[]K_EY` and the drawing calls; X_eTaL-games' G1 landed, its new ask G23 (the pane as a crate) planned as step 194, and a notice to the siblings to step interactive runs instead of replaying them; the Saga 25 retrospective.
- 14:15 `chore` Step 124 (terminal-retrofit) closed.
- 14:10 `demo` The interactive demos on the terminal (Saga 25, step 124): Mastermind's pegs and verdict and TTTML play's verdict in color where the terminal draws colors (`[]T_E`, the live demo's pane, a terminal), plain when piped, so the goldens stay; a test of the colored path in xetal-play.

## 2026-11-16

- 13:52 `docs` The live demo's screenshot retaken after publishing.
- 13:36 `chore` Step 179 (debug-dap) closed.
- 13:36 `feat` `xetal dap` (Saga 43, step 179, D197): the Debug Adapter Protocol over the debugger's core, so VS Code, Emacs (dape, dap-mode) and Neovim (nvim-dap) debug X_eTaL programs: breakpoints with conditions and hit counts, the stack, scopes and paged variables, watches and hovers, next, step in and out, continue, Step Back and Reverse Continue, `xetal/runTo`; output once in the debug console, `[]R_EAD` lines from the launch configuration. New crate xetal-dap (tests/server.rs: a session forward and back, refusals, Content-Length framing); `--lines` for transcripts (golden dap-session). A minimal VS Code extension in editors/vscode; docs/debugging.md with VS Code, Emacs and Neovim setups; the README links it.

## 2026-11-15

- 19:38 `chore` Step 193 (games-format-asks) closed.
- 19:38 `fix` Two of X_eTaL-games' asks (step 193): `f_ormat<` (and `p_anic<`, `t_odo<`) accept markup again: the copying check of the macro contracts also reads a string's plain words, so `<rect` holds `rect` and a `#000000` color hides nothing (G21; spec/macros/format-markup.case); and `xetal migrate` renames a library's helpers inside a format template's braces too (G22; golden names-migrate-format). docs/asks.md updated.
- 10:48 `chore` Step 192 (emacs-drawn-names) closed.
- 10:48 `feat` Emacs: xetal-mode opens `.xtlm` macro libraries too, and draws function names as rendered (the letter before the `_` underlined, the `_` not shown) and applied groups as D-11 says (both parentheses underlined, the `_` not shown), on by default (`xetal-draw-names`); the buffer stays ASCII, strings and comments are as typed, and the name or group under the cursor is shown as typed, so editing is never surprising (step 192). Rainbow delimiters: the rainbow-delimiters package on `xetal-mode-hook`. ERT: five new tests (21 in all).

## 2026-11-14

- 10:14 `chore` Step 177 (debug-time-travel) closed.
- 10:14 `feat` The debugger travels back in time (Saga 43, step 177, D196): step back (the reverse of step over), reverse continue (the last breakpoint hit before) and run to step k, by checkpoints and replay. New crate xetal-travel: checkpoints of the machine's state, each with the `!` slots written in its interval to put back, thinned as the run grows (at most 1,000 by default), and an output gate that shows each byte once. The machine's state is now one value, `State` in xetal-frame (copied for a checkpoint; not while a higher-order built-in is part way through), and journals slot writes while a debugger runs it. New crate xetal-replay (the store's replay counts, moved out of xetal-store): a run gone back shows no picture twice, reads its lines again as first typed and writes no file again; a stop reached going back names the files written after it, which stay written. Tests: xetal-debug tests/travel.rs (back then forward reaches the same states, `!` variables and output included; reverse continue stops where the forward run stopped; run to a step back and forward; checkpoints stay few on a long run) and tests/rewound.rs (a file written after the stop is named and not written again).

## 2026-11-13

- 13:29 `build` The doc and web components' lockfiles take xetal-repl's new dependencies (xetal-lex, xetal-render); the live demo's screenshot retaken.
- 13:01 `chore` Step 191 (repl-workspace-commands) closed.
- 13:01 `feat` Workspace commands at the REPL (step 191, D195; the user), as APL's )FNS and )VARS: a line starting with `)` lists the session's functions (`)fns`) or variables (`)vars`) with their types, or shows a definition drawn with its doc comment and type (`)def u:f_`); an unknown command or name is an error and the session goes on; commands are not kept. The browser's terminal shares the session, so it has them too. Tests: xetal-repl tests/workspace.rs; golden repl-workspace; the README shows them.

## 2026-11-12

- 18:40 `docs` Screenshots retaken after rebuilding every page (applied groups and rainbow delimiters).
- 18:36 `chore` Step 190 (rainbow-delimiters) closed.
- 18:36 `feat` Rainbow delimiters (step 190, rule D-12, D194; the user): every bracket, `()`, `{}` and `[]`, colored by its depth from four colors apart from the classes' (gray, orange, pink, white; darker on light pages), a pair alike, a stray in the error color; an applied group's parentheses keep their underline. On in the editor and the REPL's line (`XETAL_RAINBOW=off` turns it off), the live demo's Rendered pane (its "plain brackets" box turns it off), the doc site, the literate pages and the poster; `xetal render --color` and `--html` with `--rainbow` (classes `c-depth0` to `c-depth3`, `c-unmatched`). New in xetal-token: `bracket_depths`; view segments carry their bracket. A fork of forks is pinned by spec/eval/train-fork-of-forks.case. The literate documents' drawn blocks redrawn (D-11 and D-12), golden doc-site-expansions rebased on purpose (the site's code now has depth classes).

## 2026-11-08

- 17:04 `docs` The live demo's and the poster's screenshots retaken after the publish (applied groups drawn underlined).
- 17:02 `chore` Step 189 (render-applied-parens) closed.
- 17:02 `feat` Applied groups drawn as rule D-11 says (step 189, D193): `(expr)_ x` is drawn with both parentheses underlined and no `_`, in every renderer: `xetal render` (a combining low line on each parenthesis, code strings too), `--latex` (`\underline{(}`, `\underline{)}`), `--color` and the editor (the terminal's underline), `--html`, the live demo, the doc site, the literate pages and the poster (class `c-applied`, a thicker CSS underline). One rule finds the pair for all of them, `applied_parens` in xetal-token; `xetal render --raw` reads an underlined `)` back as `)_`, so the round trip holds (its property test now includes `)_`). Typing is unchanged. Goldens echo-untyped and run-echo-tour rebased on purpose (their echoed lines show the new drawing); the learn page notes it.
- 10:32 `docs` README links the new documents: the learn page (now titled five minutes, with currying, partial application and tuples), docs/several-arguments.md, docs/debugger-plan.md and docs/editors-plan.md.
- 10:19 `docs` Calling a function of several arguments, three ways (the user): docs/several-arguments.md and the demo demos/apply.xtl (golden run-apply): written out, `((1 u:f_ 2)_ 3)_ 4`; a new macro library of your own, userlibs/Apply.xtlm, whose `ap:a_pply<` writes that chain (`c"u:f_" ap:a_pply< c"1; 2; 3; 4"`, both sides code, its doc example tested); and a tuple, the idiom for three or more arguments (`u:g_ (1, 2, 3, 4)`). The style guide (docs/lang-choices.md section 16) says so; the learn page shows the tuple call; docs/idioms.md gains a row (run by its spec case). In the live demo, apply.xtl is a demo and Apply.xtlm is seeded among your files.
- 08:51 `feat` The debugger's variables and watches (Saga 43, step 176, D192): scopes (Locals, Top level, Libraries) with each value's summary and its children a page at a time (new crate xetal-inspect); watches evaluated where the program stopped and type-checked against it (new crate xetal-watch: the checker elaborates numeric code with a hidden argument per call, so an unchecked watch calling the program's function got a function back), run in a machine started from the frame (`Machine::within`, the step crate's one new builder), effects refused, a budget of transitions; breakpoints with conditions and hit counts (`n`, `>= n`, `== n`, `> n`, `% n`); a watch's value at every stop. Tests: xetal-inspect tests/inspect.rs, xetal-debug tests/variables.rs (locals and the top level in a call, a matrix by rows, watches including a call and a refused effect, a condition, hit counts, a watch's history).

## 2026-11-07

- 11:36 `design` D-11 refined (the user): the `_` of an applied group is not drawn, and its parentheses' underline is as strong as the medium allows: the terminal's underline attribute where colors are drawn, a thicker CSS underline in HTML, `\underline` in LaTeX, the combining low line only in plain text (step 189).
- 11:23 `design` Rule D-11 (the user): a parenthesized expression applied as a function, typed `(expr)_ x`, is drawn with both parentheses underlined and no `_`; spaces are never underlined; typing and the raw round trip unchanged. Step 189 (render-applied-parens) implements it in every renderer.
- 11:17 `plan` Editors and IDEs (Saga 44, steps 184-188, D191; the user): docs/editors-plan.md records the analysis and decisions: `xetal lsp` beside `xetal dap`, built from the checker, linter, completion, the doc model, the formatter and the renderer; Emacs through eglot and dape; JetBrains through LSP4IJ in IntelliJ IDEA and RustRover (a full-stack Rust, Yew and X_eTaL window, under RustRover's license), MPS not used (projectional, a second implementation); a native IDE's bases compared (Code - OSS as Positron did, Eclipse Theia, Zed in Rust, the Eclipse IDE, other JavaScript IDEs); extensions first, no fork.
- 10:54 `feat` The debugger's core (Saga 43, step 175, D190): a new component components/debug with the crate xetal-debug, a session over the steppable evaluator that stops at statements (and at applications when stepping in), keeps breakpoints by file and line, steps over, in and out, continues, and gives the call stack innermost first; the machine gains one read-only accessor, `Machine::view()` (a `View` in xetal-frame), so runs without a debugger are unchanged. Tests: xetal-debug tests/session.rs (stepping over statements to the end with the program's output, step in and out of a call, a breakpoint hit once per recursive call, the stack's names and lines, an error stopping the session).

## 2026-11-06

- 18:20 `docs` How functions take arguments (the user): the learn page gains a section, every function takes one argument (where APL's are niladic, monadic or dyadic, and often ambivalent), two-argument use is currying, partial application (`u:p_ow 2`, `(u:p_ow 3)_ 2`, a quoted symbol `('-)_ 10`, `s_wap`), a partial application as an operand, niladic functions take `@`, and composition (`c_ompose`, an atop train, `s_wap`); docs/idioms.md gains a fourth note for readers and three rows (two arguments, partial application, no arguments) beside Rust, JavaScript, Java, Python and C++, each run by spec/integration/idioms.case. The learn-xetal golden rebased on purpose.

## 2026-11-05

- 12:05 `design` The debugger's decisions (D189; the user took each recommendation): statement stops by default and expression stops on step in; time travel by checkpoints and replay; DAP first; a VS Code extension for the Visual Studio Marketplace (the user publishes it); stepping back over an effect says so and goes on. Saga 43 moved first, ahead of steps 166 and 174.
- 10:52 `chore` The live demo screenshot regenerated by the publish of 6c2fbcf0 (X_eTaL-libraries built in; the live UI check passes, the Equations integrals demo typeset and run).
- 10:45 `docs` Learn X_eTaL: a section on tuples (the user): a literal and its type, patterns (by position, nested, `_`), a pattern parameter, a tuple as `p_ower`'s state, `m_atch`, boxed tuples from `m_ap`; and what tuples do not do, each shown with its error: no one-part tuple, no indexing, no arithmetic or `=` inside, array functions take arrays only, a pattern of the wrong size, no named fields until records. The learn-xetal golden rebased on purpose for the section's output.
- 10:26 `plan` A time-traveling debugger, prioritized by the user (Saga 43, steps 175-183): docs/debugger-plan.md, one core over the steppable evaluator (stops, breakpoints, the stack, variables paged, watches), time travel by checkpoints and replay (values are immutable, so a checkpoint is cheap), macro expansions as sources (a pipeline of equations stepped stage by stage), the Debug Adapter Protocol first (`xetal dap` for VS Code, Emacs, Neovim), then 2D and 3D array views, `xetal debug FILE` and the live demo's page, with X_eTaL-ML's attention head as the acceptance case; the decisions to make with the user listed in its section 9.
- 08:01 `feat` X_eTaL-libraries in the live demo (D188, step 173; the user, 2026-10-29: `u_se< "Equations"` was not found): the collection vendored at 27478ec9 in vendor/libraries (scripts/sync-libraries.sh: 32 library files, 38 demos and their data) and embedded by a new crate xetal-collection; the store's library finder looks there after your files and the standard libraries (xetal-lookup `add_collection`), in the page and in the worker. Open lists the collection's libraries and demos (`Equations/integrals.xtl`), whose `e:e_q<` call the Rendered pane typesets; the terminal page's shell reads them too (`xetal run Equations/integrals.xtl`); the Csv demo's `cities.csv` is seeded among your files. The command line is unchanged. Tests: xetal-collection (Equations imported with nothing saved, the integral's value, the notation drawn), xetal-web (every collection demo runs, boxed and as a notebook; every collection library checks); a UI check opens the integrals demo, finds the KaTeX math and runs it. README, the Help dialog, docs/architecture.md.

## 2026-11-04

- 10:49 `docs` Learn X_eTaL: a section on binding and mutability (the user): a plain name is bound once (`error[rebind]` when bound again, at check time), a lambda may bind its own name and leave the outer one alone, a `!` variable is bound again but keeps its first type (`error[type-mismatch]`), and `[]E_X` unbinds a name only at the REPL (`error[erase-outside-session]` in a file); the errors shown as comments, each pinned by its spec case (reject-rebind, reject-mutable-type-change, reject-erase-in-file). The learn-xetal golden rebased on purpose for the two new lines of output.
- 10:45 `docs` docs/idioms.md's two tables put X_eTaL first, beside the idiom's name, then the other languages by first release, newest first (the user: alphabetical columns pushed X_eTaL off the right of a narrow page): Rust, JavaScript, Java, Python, C++; Uiua, BQN, ngn/k, J, GNU APL. The mainstream table reordered in docs/idioms.template.md; the array table ordered by scripts/idioms.py (`ORDER`), the Rosetta data unchanged.

## 2026-11-02

- 13:47 `docs` docs/reg-rs-improvements.md: an audit of the 271 reg-rs goldens (read whole, matched against the spec cases): two pin wrong output (run-table-errors names []T_ABLE for []L_IST; macros-notation-drawer-missing spans the takes: line), 11 run the release binary the sample gate no longer builds, about 15 hide an exit code or output, 23 duplicate spec cases or each other, 15 are brittle, 9 descriptions claim more than they test; each with its fix. Nothing changed yet.
- 09:54 `chore` The live demo screenshot regenerated by the publish of abdd371d (the terminal shell and the libm built-ins live; the live UI check passes all 23 checks, the terminal's screen equal to `xetal edit --screen`'s golden row for row).

## 2026-10-30

- 18:17 `feat` The libm built-ins (B20, D187, step 169; X_eTaL-ML's ask M19 and X_eTaL-libraries' X22, the rule approved by the user): `t_anh`, `s_qrt`, `e_xpm1`, `l_og1p`, `e_rf` and `e_rfc`, each `Num a => a -> Float` item by item, beside `e_xp` and `l_og`: a built-in is what libm gives at full accuracy and a library cannot write as well, the rest stays in libraries. `s_qrt` of a negative number and `l_og1p` of -1 or less are `error[domain]`. erf comes from the libm crate (Rust's std has none), which builds for wasm32; its `e_rf 3` is one unit in the last place from glibc's. Spec cases eval/libm (tanh without cancellation or overflow, the correctly rounded root, expm1 and log1p beside the subtractions that lose every digit, the normal CDF), eval/reject-libm-domain and -log1p; six reference entries; docs/status.md regenerated; lang-choices B20; the ledger: M19 landed, with a notice to the siblings to drop their private versions at the next re-pin.
- 08:40 `docs` docs/subtyping-research.txt (the user's): an archival research conversation on algebraic subtyping (MLsub, Simple-sub) and X_eTaL, where its Hindley-Milner typing stands, the costs and benefits of subtyping, and structural subtyping for tuples first; not normative, as docs/research*.txt are not.

## 2026-10-29

- 13:10 `feat` A shell in the browser's terminal (D186, step 165; the user, 2026-10-21): the terminal page opens a shell (new crate xetal-shell, components/cli) on the file in xetal edit; Ctrl-Q quits the editor to a `$` prompt as in a terminal (a second Ctrl-Q when unsaved), where `xetal` and its subcommands run through xetal-command as the binary runs them, `xetal repl` is the REPL on the same line editor, `xetal edit FILE` reopens the editor, and `help`, `ls`, `cat`, `clear` and `exit` are its own words; text edited and not saved is kept, and `exit` (or Ctrl-D) hands the file last edited back to the three panes. Open on the terminal bar edits a demo, a library or one of your files. Files are your store, then the demos, then the standard libraries; a host without a disk now finds a program's libraries in its store (xetal-lookup `libraries_in_store`), so a run from the shell imports your saved libraries. The line editor and the REPL take the shared key type, their terminal loops behind a `terminal` feature, so they build for wasm. `xetal edit FILE --screen --keys KEYS --size COLSxROWS` prints the editor's screen after the keys (Vim's notation, `<C-r>`, new in xetal-keys); goldens edit-screen-run, edit-screen-lint, edit-screen-bad-key pin it, and the nightly UI check types the same keys in the page and compares its rows with the golden row for row. Tests: xetal-shell tests/shell.rs, xetal-keys (key notation), xetal-lookup tests/no_disk.rs, xetal-webtui (the page's rows are the screen dump). README, the Help dialog, docs/architecture.md, docs/ui-nightly.md.
- 13:10 `docs` Learn X_eTaL in five minutes (the user, 2026-10-27): docs/learn-xetal.xtl, a runnable page in the style of learnxinyminutes.com, mostly code explained by its comments, each line saying what it prints; docs/learn-xetal.md shows it and how to run it; the golden learn-xetal pins its output; a line in README.
- 08:16 `plan` X_eTaL-ML's ask M20 taken as step 172 (n-wise-reduce): APL2's `N f/ V`, every window of N items reduced, a negative N reversing each; the spelling to decide with the user first (recommended `2 '- n_wise c`, placed as `p_ower` places its count). The ledger: M20 planned; docs/asks.md regenerated.

## 2026-10-25

- 08:44 `refactor` The command line as a library (step 145, X_eTaL-extensions' ask E3; the first part of step 165): a new crate xetal-command in components/cli holds the arguments, the stages, the notebook (`--echo`) and `--context`, moved from xetal-cli; `parse` reads the arguments as the binary does and `run` runs a command against a `Host`: files through a `Files` trait (the disk, or a browser's store), the output and error streams as writers, and a seed for a run that names none (the browser has no clock to seed from). The `xetal` binary is a thin shell over it with the process as host, keeping `repl` and `edit`, which take the terminal. Behavior unchanged: all 267 goldens pass; the `just --list` golden rebased for the `spot`, `ui-check` and `ui-nightly` recipes it predated. Tests: xetal-command tests/command.rs (output to the host, files from the host, stages' text, lint's findings, the interactive commands left to the host, the host's seed). docs/architecture.md; the ledger: E3 landed.

## 2026-10-23

- 11:47 `plan` X_eTaL-ML's asks (docs/xetal-asks.md there) read and taken into steps: 167 pictures-per-run (M14: a run's `[]S_HOW` pictures and the replay counters belong to the run, not the process), 168 doc-title (M15: `xetal doc --out --title`), 169 libm-builtins (M19, with X22: t_anh, s_qrt, e_xpm1, l_og1p, e_rf, e_rfc, by the rule that a built-in is what libm gives at full accuracy; the rule to confirm with the user first), 170 code-string-escape-hint (M18: the unknown-escape error and the string lints point to `c#"..."#`), 171 macro-alias (M11 and X14: the importer's alias in a macro's expansion, a decision with the user first). The ledger: M17 landed (code strings), M11, M14, M15, M18, M19 planned at their steps, M16 planned at Saga 22; docs/asks.md regenerated.

## 2026-10-22

- 17:46 `plan` Step 166 (discarded-value-lint) recorded from the user's report: `{ _r > 0 ; _r < 0 }` lints clean though `_r > 0` is dead (`;` separates statements, a block's value is its last), so a lint `discarded-value` for a non-last statement that binds nothing, guards nothing and calls no effect, with a sure fix that deletes it. The live demo screenshot regenerated by the publish of 3fffbd4a (the one-Ctrl-Q fix; the live UI check passes all 23 scenarios).

## 2026-10-21

- 21:39 `fix` The terminal page leaves on one Ctrl-Q, unsaved or not: the text goes back to the three panes, so nothing is lost (the terminal's second-Ctrl-Q confirmation stays for a real terminal). Found by the nightly UI check against the live page.
- 21:25 `fix` The terminal page's Ctrl-R no longer hangs the page (the user, 2026-10-21): a run seeded its dice from the system clock, which a wasm page cannot read (the panic left the module dead), so the page now gives the editor a seed before each key (`Editor::seed`, `run` takes it) and installs the browser clock as the worker does; test a_given_seed_makes_a_run_repeatable. F5 runs beside Ctrl-R in both hosts (`Code::F`), since VS Code's terminal keeps Ctrl-R for its own history; the status line says so. A type mismatch's article goes by sound: `x` is a Unit, not an Unit (xetal-why `article`; the user's report).
- 21:06 `feat` The terminal editor in the browser (D185, step 161; the user, 2026-10-21): a second live demo beside the three panes, `xetal edit` itself drawn in the page (the Terminal button, or `#tui`), one screen with its own bar, Ctrl-Q or the bar's button handing the text back. One editor serves both hosts: xetal-keys gets a key type of its own (`Key`, `Code`; a terminal's crossterm event converts into it behind the crate's `crossterm` feature; Ctrl-. zooms beside Ctrl-T, which browsers keep), xetal-edit saves through the store in use and finds libraries through an injected `Libraries` (`Editor::with_text`), its terminal loop behind a `terminal` feature so the crate builds for wasm (ratatui without crossterm). New crate xetal-webtui: ratatui's in-memory backend, its cells joined into styled runs with the theme's colors as CSS classes and the cursor marked, the page's key names mapped to the editor's. The nightly UI test gains a Terminal check; the Help dialog, README and D185 say how. Tests: xetal-webtui tests/webtui.rs (key names; the screen rows from a typed program), xetal-keys (Ctrl-.), xetal-edit (unchanged, on the same in-memory backend).
- 19:53 `docs` docs/user-macro-design.md: macros defined in the program itself (`u:name< := { ... }`, called before or after the definition in a file, defined before use at the REPL; expanded as an on-the-fly macro library and stripped from the program), what it touches and the estimate; recorded with the user, deferred, no saga step. Also what macros can already do at expansion time: import libraries, compute, read their text as data, perform effects.
- 19:17 `feat` Completion offers the system macros (`i_`: `i_f<`, `a_s`: `a_ssert<`, from System.xtlm's `s:` definitions, called unprefixed) with the first line of each doc comment; an imported library's exports show the first line of their doc block too (was the last). The README's live demo screenshot, regenerated by the publish, shows the Lint button.
- 19:11 `build` Nightly UI tests of the live demos (step 159; the user, 2026-10-20): scripts/ui-check.py (Python through uv, Playwright, a headless Chromium or the one UI_BROWSER names) opens each site in scripts/ui-scenarios.toml, compares the footer's build stamp with the repository's main, types each scenario into the ASCII pane and checks the Rendered pane's glyphs, the Types pane and the output after Run, and exercises the chrome (Help and Escape, Open, Save as across a reload, Ctrl-. zoom, Tab focus, Lint and Fix 1, the completion list and Tab); a failure leaves a screenshot under work/ui/ and the exit status counts them. scripts/ui-nightly.sh pulls main, runs it, keeps work/ui/DATE.log and opens a GitHub issue on failure; scripts/ui-nightly.service and .timer are the systemd user units for the always-on Arch machine (03:30, persistent); docs/ui-nightly.md has the install steps; `just ui-check`, `just ui-nightly`. Run by hand against the published site: 20 checks pass.
- 18:22 `feat` Completion in the editors (D184, step 160; the user, 2026-10-21): a new component complete/ with the pure crate xetal-complete, the candidates for the word at the cursor, sorted by label: built-ins by typed prefix or plain letters (`r_` or `ran` offers `r_ange`, the type as the detail; `[]S` offers `[]S_HOW`), the text's own `:=` definitions with their line, library names inside the string after `u_se<` (the standard libraries, the macro libraries, the saved files), an imported library's exports after its alias (`s:m` offers `s:m_ean` with its doc line), `_l` `_r` `_u` after a lone `_` in a block, and the levels, lints and groups after `# lint:`. The live demo (new crate xetal-suggest): the list under the ASCII pane after a 300 ms pause, Tab or Enter accepts, the arrows choose, Escape closes, a click takes a row. `xetal edit`: a popup at the cursor after a character of a name, Tab accepts while it is open (and moves the focus otherwise), Escape closes; the REPL: Tab completes, Tab again cycles. docs/input.md Completion, the Help dialog, README, docs/architecture.md. Tests: xetal-complete tests/complete.rs, xetal-edit, xetal-line.
- 14:30 `feat` The editors lint (D183, step 158; the user, 2026-10-20): the live demo has a Lint button beside Run and `xetal edit` has Ctrl-L, both the driver `xetal lint` uses (`lint_with`, its libraries found as the editor's runs find them: the browser's store, the file's directory), the findings in the pane below the source as the command prints them (code, message, place, the note after a lint's first, the count always), warnings yellow, a denied finding or a program that does not load red. A second click (Ctrl-L again) makes the fixes the findings carry in the source, unsaved, and lints the result; the button reads `Fix n` while there are any; editing or running returns the pane to the types or the output. New crate xetal-report (components/lint) shapes the report once for both editors; xetal-buffer gets `replace`; the Help dialog, docs/lint.md, README and docs/architecture.md say how. Fixed forward: two xetal-linter tests still expected an unused parameter to carry no fix (step 157 gave it `_u`; the no-fix case is now the typed `int-condition`), two render files were not rustfmt-clean, and the cli and rosetta lock files were stale. Tests: xetal-report tests/report.rs (line for line what the command prints), xetal-play (a library from the store), xetal-web (every demo lints), xetal-edit (Ctrl-L twice), xetal-keys. Steps 160 (autocomplete), 161 (the CLI in a browser terminal), 162 (font hint) and 163 (glyph self-test) recorded from the user's questions.

## 2026-10-20

- 12:50 `build` Checks do not gate (the user, 2026-10-20; CLAUDE.md "Checks"): before a commit only the compiler, clippy, the touched crates' tests and sw-checklist; push and publish first, then `just spot` (scripts/spot-check.sh: the next fifth of the goldens in a cycle kept in work/spot.cursor, plus the spec cases) in the background, `just gate` once per train or step close, all the tests only when asked or at the end of the day. The sample gate builds the debug CLI only and hands it to the reference and asks checks through `XETAL_BIN` (one compile instead of two after a change low in the stack); scripts/reg.sh builds debug only. Also `function()` in the parser back under 50 lines (the two never-read messages are constants).
- 11:40 `feat` The unused parameter `_u` (L8, D182, step 157; the user with the blog agent): `{ x _u -> x }`, `{ _u -> 42 }`, `{ a ~_u -> a }`, repeats allowed; a token of its own, a parameter in a parameter list only (in a body or a shorthand lambda, `bad-lambda-arg` says to name it), lowered to the hidden name a pattern gets so nothing reads it, exempt from `unused-binding` with no directive, typed as any `a`, printed back by fmt, drawn as the lower one-eighth block (U+2581) beside alpha and omega in every view and typed back by the inverse, classed with the lambda arguments in the editors. The `unused-binding` finding on a parameter now carries the fix `_u` (`~_u` for a lazy one), so `xetal lint --fix` rewrites it. Audit of lib/, userlibs/ and demos/: the only parameters nothing reads were the six behind `# lint: allow unused-binding` (K in Combinators, n_othing and j_ust in Maybe, two e_ach counters in TTTML, k_eep in the tour); all six are `_u` now and the directives are gone; tour.org follows the tour. Goldens rebased on purpose: lint-unused, lint-fix-unused (the fixture's parameter is fixed to `_u`), lint-explain-unused, lint-pedantic, lint-style, lint-deny, lint-allow-lint-over-group (the message names the fix), run-echo-tour. Spec cases lex/unused-param, syntax/unused-param, syntax/reject-unused-read, syntax/reject-unused-shorthand, eval/unused-param, render/unused-param; docs lang-choices L8, design D182, lint.md, input.md, README.

## 2026-10-19

- 23:10 `feat` The Combinators library has Curry's Phoenix (`c:P_hi`, the fork as a bird: `Phi x y z w = x (y w) (z w)`) and Psi (`c:P_si`, `Psi x y z w = x (y z) (y w)`), the two birds trains name that Smullyan's list lacks (the user, 2026-10-19), with doc tests; the combinators demo shows both (goldens run-combinators and type-combinators rebased), docs/birds.md lists them (40 typed birds), the macros-and-trains table names them, and trains.org calls the library's `c:P_hi` instead of defining its own.
- 22:40 `refactor` The lambda arm of the shape lint's `infer()` goes through `block()` with a default fact instead of repeating its parameter match: #151 left `infer()` at 52 lines, over sw-checklist's 50; no behavior change.
- 22:05 `refactor` The code-string check of a macro call moves out of `user()` into `strings()` in xetal-expand: #150 left `user()` at 61 lines, over sw-checklist's 50; no behavior change.
- 20:45 `feat` The shape lint follows a tuple binding and a block applied at once (D180): `(O, Ho) := (1, 3)` binds single numbers and `({ @ -> ... } @)` is its body, so an equation macro's result (Equations' expansion) has a shape and a later mismatch is `shape-mismatch` before the program runs, with no `r_equireShape` written by the library. Golden lint-shape-blocks.
- 20:15 `feat` A code string on a side a macro takes as text or as a notation is `error[string-kind]` with the drop-the-c fix when its inside is not X_eTaL (B2, D181), not the lexer's `bad-number` inside the string; `xetal lint --fix` makes that fix. Spec cases reject-code-on-text-side, code-on-text-side-lexes; golden macros-code-on-notation.
- 21:30 `fix` An import line is drawn as typed in every view (D179): the editors and `render --html` drew `"e:" u_se<` as `áµâ¼uÌ²se<`, the alias raised with a raised `=`, which readers took for a bug and `xetal render` never did; the special case is removed, goldens rebased for that line.
- 18:10 `chore` draws lane: step 1 (main's step 154) complete; the lane saga archived under lanes/draws/.agentrail-archive/.
- 18:05 `feat` Notations drawn by the library (step 154, D178, MC32): a macro side may be `notation` (`## takes: text notation`) with `## draws: m_acro<` naming the macro of its library that draws it; the program phase runs the drawer per call and records the drawing on the call's site; HTML views (`render --html`, the doc site, the literate pages) show the strings as one KaTeX math box after the macro name, the live demo's Rendered pane too (new component katex), the terminal and `xetal edit` the typed text styled as notation; `bad-contract` for a notation without a drawer, a drawer without a notation or one the library lacks. New crates xetal-notations (macro) and xetal-notate (view). Goldens render-color-notation, render-html-notation, macros-notation-run, -no-drawer, -drawer-missing.
- 16:40 `build` scripts/reg.sh raises the open-files limit (`ulimit -n 4096`) before the parallel golden run: reg-rs starts all 260 goldens at once, and macOS's default of 256 open files per process failed 40 of them with "Too many open files" (the user, 2026-10-19; confirmed by raising the limit by hand).
- 17:25 `fix` `xetal fmt` keeps a macro call that stands as a statement of its own unparenthesized (D177): a formatted file with an import (`"m:" u_se< "Macros"`) or a `d_ef<` was refused or changed meaning. Golden fmt-macro-statements.

## 2026-10-18

- 13:45 `docs` Code strings checked, as built (step 112): docs/code-strings.md says what each tool checks and what the partial type check cannot see; the README syntax row says where code strings are checked; a notice for the siblings in docs/asks.md (say `code` in `## takes:`, write `c"..."` where code is taken; every code string must lex); plan step 1e done.
- 13:32 `feat` `xetal fmt` writes a code string on a macro's side with its inside in canonical form (step 112, D176): `c"n  =  0" i_f< c"p_rint!   1;n * 2"` becomes `(c"(n = 0)" i_f< c"(p_rint! 1); (n * 2)")`, in the form written; an inside that does not parse, and a code string in a value position, are kept as written.
- 13:28 `feat` Two lints for code strings (step 112, D176), in a new component, codecheck: `string-kind` (a plain string where a macro takes code, or a code string where it takes text; the fix adds or drops the `c`, the value kept) and `code-check` (the inside of a code string on a code side checked before the program runs, as a lambda over the names it uses; an unknown function or a type that cannot fit is denied, inside the string; the ordinary lints run there for macros that parse their text). Call sites record their contract's takes and code. demos/macros.xtl and the Rosetta demos take the fix. Golden lint-code-strings; lint-list rebased (two new lints). docs/lint.md.
- 13:17 `feat` Code strings checked with the file (step 112, D176): a macro contract's side may be `code` (`## takes: @ code`); every code string's inside is lexed before any macro runs, and one on a code side is parsed as a lambda's body, errors placed inside the string. System.xtlm and lib/Macros.xtlm say `code` where they take X_eTaL, their examples written as code strings. New spec cases for each error kind; goldens macros-bad-contract and two spec messages rebased on purpose (they now name code).
- 12:24 `feat` Code strings in the other front ends (step 111, D175): the Emacs mode colors a code string's inside as code (an escaped inner string stays a string, the delimiters keep the string face) and draws `|>` and a touching `$` as triangles; the `#`s of `r#"..."#` and `c#"..."#` no longer open a comment there. `render --latex` sets the inside token by token, and a label is `{\scriptstyle\triangleright}` (KaTeX has no `\smalltriangleright`, so every label failed in the gallery); the gallery takes a code string spanning lines as one entry (3838 lines, 0 rejected). The syntax poster's panel 10 shows `@ f:p_ipe< c"x |> f_ $h"` typed and drawn; the picture recaptured. spec/lex/code-strings.case runs the README's new syntax row; a live-demo test (xetal-play). docs/code-strings.md as built.
- 09:58 `build` Cloud setup: rsync (the siblings' page builds) and `xetal-chrome`, the preinstalled Chromium headless as root without its sandbox, for the siblings' browser checks (`CHROME=/usr/local/bin/xetal-chrome`; otherwise every page reads NOT LOADED); docs/cloud-setup.md.
- 07:33 `build` Cloud sessions set themselves up: `scripts/cloud-setup.sh` installs agentrail, reg-rs, sw-checklist and sw-markdown-checker from their repositories, just and trunk prebuilt, the wasm32 target, Emacs, cairosvg and pillow, and clones X_eTaL-libraries and X_eTaL-ML beside this repository; idempotent (a rerun takes seconds); docs/cloud-setup.md documents it and the cloud's known differences (cli-too-deep on Linux, the gate's .venv race); CLAUDE.md points to it.
- 07:31 `build` The `publish` recipe in the just smoke list (skipped: it force-pushes gh-pages); the full gate on 6ac433f9 otherwise passed every component, the browser build and the end-to-end checks. The site published to gh-pages and GitHub Pages switched to that branch (D164).

## 2026-10-17

- 19:50 `docs` Merge #140: docs/errors.md regenerated with the lint lanes' warning codes (117 codes; `scripts/errors.py --check` passes).
- 18:54 `fix` Clippy in xetal-contract (a redundant closure) found by the full gate.
- 17:58 `test` Merge #133, #135, #137: the lint component's tests, locks and lint-list after the train; the require-shape spec cases in Saga 27's located form; xetal-program's macro tests one at a time (the process-wide Boxed setting).
- 17:57 `build` The full gate's empty test-flag array under `set -u` (bash 3.2), which stopped every `--full` run at its first component.
- 17:55 `refactor` `doc_tex` beside the comment kinds: latex.rs back under seven functions after the glyphs merge.
- 17:52 `build` Locks regenerated after the train; stale pages a warning in every gate, the nightly rebuilding and publishing them after its full gate (release train).
- 17:47 `test` Goldens and spec cases rebased for the train: the lint list with the new lints, the `publish` recipe in `just --list`, located errors on the require-shape cases and cli-too-deep.
- 17:40 `feat` Merge #132: the origin-aware lints read macro contracts (D174); merge of #130's rename commits (the same rename already on main).
- 17:29 `build` Train fixes after #128, #129, #130, #131: lint catalog entry boundaries, one `xetal-lex` line in the lint manifest, the driver on `Diagnostic::fix()`; Saga 27's decisions renumbered D169-D173 and lint-xtlm's D168; locks and status regenerated.
- 17:04 `feat` Merge #131 (Saga 27: every diagnostic located, type mismatches explained, hints, the type-errors document, ask E5), #129 (macro library lints, D168), #130 (the shape lint with `r_equireShape`, the string lints; D166, D167), #128 (Saga 42 integrals plan, the site on gh-pages D164, doc-comment glyphs D165).
- 16:58 `feat` Merge #126 (lint directives found from the lexer's tokens) and #127 (origin-aware lints: macro-capture, unused-anaphor, macro-internals, D162); `Table::contract` records each call's site.
- 16:18 `fix` xetal-expand's binds.rs restored, deleted by accident in 53130942 (a staged deletion swept into a docs commit); main built again.
- 17:40 `feat` The lints read macro contracts (Saga 40 step 12, D174): a recorded macro call carries its span and `## uses: parsed`; a finding anywhere in a parsing macro's expansion is `macro-internals`, and a parsing macro's binders are never `macro-capture`.
- 17:30 `feat` Macro contracts (step 110, MC31, D163; the user, from the Equations case): `## takes: text text | @ text | text @ | @ @` checked before a macro runs (`bad-macro-call` at the side that differs), `## uses: copied` (the default: every name and number of each argument must reach the expansion, text handed on inside a string counting; `unused-argument` at the argument naming what was dropped) or `## uses: parsed`; a malformed line is `bad-contract` when the library loads. New crate `xetal-contract` (components/expand) replacing `binds.rs`; `Macros::contract` replaces `Macros::binds`; `xetal doc` shows `takes` and `uses`. Every macro in System.xtlm, Macros.xtlm and Combinators.xtlm declares its shape (`a_ssert<` excepted: its note is text or `@`); `e_ach<`, `c_fg<`, `i_nclude<`, `Y_<` and userlibs/Repeat.xtlm's `t_imes<` say parsed. Spec reject-contract-shape and six MC22 cases now refused before the macro runs; goldens macros-unused-argument, macros-uses-parsed, macros-bad-contract; doc goldens carry the two fields. docs/type-check-macros.md approach 10 done. Libraries elsewhere whose macros parse (Equations, Tags, Dates) say `## uses: parsed` at their next pin bump.
- 17:00 `feat` Doc comment glyphs (step 120, I4, D165; decided with the user, option C): the decorated view draws `##` as a lamp and a light vertical and `### ` as a lamp and two heavy horizontals with the heading bold; plain `#` keeps its lamp; doc text has its own style in the terminal, the TUI, the web, the doc site, LaTeX, the poster and the literate drawings; README's notation table has the rows; eight goldens rebased for the glyphs only.
- 16:45 `build` The site moves to the gh-pages branch (step 119, D164; approved by the user): pages/ is gitignored and untracked on main (history kept); `just publish` (scripts/publish-pages.sh) force-pushes it from a clean, pushed main as one orphan commit; scripts/seed-pages.sh seeds a fresh clone's pages/; check-pages.sh warns when the site is behind; the Pages workflow is removed. Once after merging: `just publish`, then switch GitHub Pages to the branch.
- 16:30 `plan` Saga 42, integrals (step integrals-plan; the user): docs/plan.md plans convolutions and numerical integration after the pipelines from docs/convolutions/ (goal, what the note asks for, what X_eTaL has and lacks, eight decisions for the user, nine steps with tests first, the asks to send); the note's oracle numbers (10 16, 14 20, 1.0) checked on main, its `e:q_<` corrected to `e:e_q<` (D160).
- 16:45 `feat` Origin-aware lints (Saga 40 steps 10 and 11, D162): `macro-capture` warns where a call's text reads a name the macro wrote and bound without `[]G_ENSYM` or `## binds:`; a finding in code a macro wrote is no longer the caller's (`unused-anaphor`, `macro-internals`, both pedantic); each macro call is recorded in the source map with its binds; Macros' `b_inds<` declares `## binds: x`.
- 17:05 `release` Readable errors (Saga 27 step 5, the readable lane): docs/errors.md lists every error and warning code a spec case or golden shows, with an example message and where to see it (generated by scripts/errors.py from spec/ and reg/, `--check` to compare); the README links it and the type-errors document; CHANGES and the register (D169-D173).
- 16:54 `feat` An error inside a library also names the program line that called into it (ask E5, D173): the machine's call frames keep their call's span, an unwinding error is labeled at each call, and the loader keeps the program's innermost call (`::: PROGRAM:LINE:COLUMN`, `called from the program here`). Golden lib-runtime-error-caller.
- 16:50 `docs` Type errors, read (Saga 27 step 4, D172): docs/literate/type-errors.org, how to read an error, then seven common mistakes, each a wrong program, its error and the fix; programs in docs/literate/type-errors/, a golden each (type-errors-*); linked from the README, the tours page and the live demo's Help.
- 16:48 `feat` Hints for the common type mistakes (Saga 27 step 3, D171): Int and Float mixed (`f_loat`, `f_loor`, `c_eiling`), a Float as a condition or count, a box and its value (`d_isclose`, `e_nclose`), a function still waiting for an argument or missing its quote, a value applied as a function, text where a number is wanted; shown as `= help:`. Seven spec cases in spec/errors.
- 16:46 `feat` A type mismatch says where each side's type came from (Saga 27 step 2, D170): labels at each operand and at the binding that typed it (`` `m` gets its type here: `/` always gives a Float``), a lambda's parameter, a literal, a string, and the built-in's type as a note. New crate xetal-why; four spec cases in spec/errors.
- 16:37 `feat` Every diagnostic located (Saga 27 step 1, D169): `--> FILE:LINE:COLUMN`, the line, and the place underlined, as rustc shows an error, in the CLI, the REPL (`repl`, lines as typed), the notebook, the editor and the live demo; one form for one file and many. The 232 spec cases with an error and 32 goldens rebased on purpose.
- 14:56 `design` Code strings refined with the user: `c"..."` keeps ST1's escapes and `c#"..."#` is verbatim (ST4's `#` rule), both multi-line; an unescaped `"` inside plain `c"..."` would need a look-ahead heuristic (rule 3), so inner strings are escaped or written in the `#` form; code strings nest one level only (a code string inside the inside is drawn as a string). ST5, docs/code-strings.md, the plan row.
- 14:54 `design` Code strings are `c"..."` alone, multi-line, with escapes; the `cr"..."` raw code form proposed and dropped (the user: `r"..."` stays the verbatim text form). ST5, docs/code-strings.md, the plan.
- 14:40 `plan` Code strings in the editors: both the terminal editor and the live demo draw through xetal-view, so step 111 decorates a code string's inside there, including an open code string as you type; step 113 editors-expanded-view queued (the Expanded view in both editors, the Help texts reconciled).
- 14:36 `design` Code strings decided with the user (ST5; the blog agent's ask M17 in X_eTaL-ML): a string whose inside is X_eTaL, declared as a token, the same Char value, rendered as code, an equation staying a plain string. docs/code-strings.md says what the lexer, parser, formatter, linter, type checker and macro contracts can then check before any macro runs, what they cannot, and the order: step 111 the literal and the view, step 112 the checks.
- 14:16 `docs` Saga 27 notes the blog agent's finding: a one-file program's error is a byte range, a program with an import gets `FILE:LINE:COLUMN` (`xetal_sources::describe`), so macro-generated code's errors look located and plain code's do not; step errors-located makes one form; which operand is the whole number belongs to errors-explained.
- 14:13 `plan` Step 110 macro-contracts inserted (the user: `## takes:` and `## uses: copied|parsed` contract lines checked by the macro runner, MC31); later steps renumbered.
- 10:02 `docs` docs/spatial.md describes the equation grammar as extended with the user (X_eTaL-libraries): sums as parenthesized terms of a larger expression, `prod` `max` `min`, the functions `exp log sqrt abs max min`, one grammar read three ways with the reprint compared at every call.
- 09:39 `docs` `a_ddAxis`, not `a_dd_axis` (the ML agent's report): a function name has one underline, a later `_` starts an axis subscript; the plan and the design docs say the bias helper's name correctly.
- 09:16 `docs` The Equations case (three silent wrong answers found writing about the library; fixed in X_eTaL-libraries ed91e6d): docs/spatial.md states the grammar's rule (every reading rule uses all of its text or refuses it; `^` tightest, right to left); docs/type-check-macros.md adds approaches 9 to 11 (total parsing for macro authors, an unused-argument check in the macro runner, a lint for `.xtlm` readers) and the case; the limitations review gains L8 to L10.
- 08:10 `design` Plain names (step 108, D161; the user): `s:r_ange` is `s_pread`, demos/sub.xtl is dyadic.xtl, Macros' `t_hree<` is `b_inds<`; goldens, the spec case, the tour and literate documents follow; the libraries' renames (`s_ummary`, `d_ate`, aliases `pl:` `li:` `ch:`) are in X_eTaL-libraries.

## 2026-10-16

- 07:34 `design` The equation macro is `e:e_q<`, not `e:q_<` (D160; the user): a name must read under any alias; renamed in X_eTaL-libraries and in the design documents here.
- 07:29 `feat` `xetal expand` and the live demo's Expand lay a macro's text out as a program where a line is longer than 80 columns (step 107, D159; the user): one statement per line inside blocks, nested blocks indented, long expressions broken inside their parentheses; spelling, order and error map kept; the user's lines untouched. New crate xetal-reflow; golden macros-demo-expand rebased.
- 19:56 `fix` Boxed no longer breaks macros (step 106, D158; the user's report): a macro's text is printed plain while it expands, whatever `--box` or the live demo's Boxed toggle says for the program's output, which drew every expansion as a box that could not lex (`error[non-ascii]` at the call, every macro in every program). Tests: the expansion under Boxed (xetal-program), every Open-menu program run plain, Boxed and as a notebook with the libraries checked (xetal-web), a golden of `run --box demos/macros.xtl`.
- 19:30 `feat` JuliaMono from jsDelivr (step 105, D157): the live demo, the doc site and the literate pages declare `@font-face` for JuliaMono Regular (cormullion/juliamono v0.63.2, SIL OFL, swap; the live demo preloads it), so decorated source is drawn in JuliaMono whether or not it is installed; nothing redistributed.
- 18:42 `plan` Saga 41's libraries move to sibling repositories (the user's choice): equations to X_eTaL-libraries as `Equations` (its Saga 12; pin, oracle done), pipelines to X_eTaL-ML; kept here: a canary macro library, the shape lint, the limitations review; integrals after pipelines.
- 18:22 `test` xetal-eval's closures_keep_captured_values rebinds n in a nested scope: it rebound n at the top level, refused since names are bound once (M1, step 091); found by step 100's affected gate, the first to run eval's tests since.
- 17:15 `feat` Raw strings in Emacs (step 100): xetal-mode marks `r"..."` and `r#"..."#` as string fences (quotes, `#` and backslashes inside are text, across lines), with an ERT test; README's syntax table shows raw strings; ST4 notes how a macro sees a raw argument's newlines.
- 17:05 `docs` README links the blog series on array languages (https://blog.softwarewrighter.com/series/#array-languages), under the live demo link and first in Documentation.
- 16:50 `feat` Raw strings (step 100, ST4, D156): `r"..."` and `r#"..."#` lex verbatim and may span lines (the same Char vector as `"..."`); `xetal fmt` keeps the form written (the canonical printer moved to a new crate, xetal-fmt); a raw macro argument is passed as written, its errors still located inside it; spec cases and tests in the lexer, formatter, expander and view; the LaTeX gallery takes a raw string spanning lines as one piece; xetal-lex regrouped (string forms in `string`, `^` exponents in `literal`) to stay within sw-checklist's limits.

## 2026-10-15

- 12:25 `design` Pipelines decided with the user (Saga 41 step 1b, D155) from docs/xetal-ml-pipelines-design.md (the user's proposal, committed): `@ e:p_ipe< "X |> W1 nn:d_ense it |> nn:r_elu"`, X_eTaL stages with `it`, ` : name`, shape annotations checked by a planned shape lint and at run time; raw strings decided (ST4, docs/lang-choices.md) for one stage per line; docs/spatial.md, docs/eq-rationale.md, docs/type-check-macros.md (approach 8, the shape lint) updated; docs/spatial-poc/pipes-oracle.xtl gives five examples' expected outputs; steps raw-strings, spatial-pipeline-macro and shape-lint planned.
- 10:50 `docs` The four probes behind docs/type-check-macros.md committed as docs/spatial-poc/probe-*.xtl (a text array, a rank-2 array, too few indices giving a silent wrong answer, an unknown index), each linked from its table row so the findings can be rerun.
- 10:40 `design` Spatial equations decided with the user (Saga 41 step 1, D154): docs/spatial.md (the call `"Y[o,h,w] | O Ho Wo" e:q_< "sum c:=0..C - 1, ... | summand"`, explicit extents, math precedence in the strings, run-time index errors, `e:q_<` / `e:t_ex<` / `e:b_oth<`, expected outputs), docs/eq-rationale.md (seven ways to write the call compared), spec/spatial (six cases pinning the review's corrections), a pipeline step (099) planned for left-to-right ML data flow; docs/type-check-macros.md (what a macro's string arguments let slip to run time or to a wrong answer, seven ways to catch it earlier, a plan).

## 2026-10-13

- 10:30 `fix` `xetal doc` no longer warns doc-unattached at a `##` block inside a function body, above a local binding (step 097, D153); X_eTaL-ML's Net.xtlm and Sample.xtl warnings came from this.
- 09:30 `chore` Merged PRs #124 (hygiene by choice, []G_ENSYM, X19) and #125 (lint fixes for names and renames, Saga 40 step 8); their register entries renumbered D147 to D151 and D148 to D152 (steps 095 and 096 had them), the lint lane's plan section kept as it wrote it.

## 2026-10-12

- 17:15 `fix` Type inference is deterministic (step 096, D148, X_eTaL-games' ask G20): a group of mutually dependent top-level definitions closes its functions first, then its values, in source order, instead of in hash-map order, so a program gets the same type every run; an undefined-name error names the earliest such name.
- 16:30 `feat` Renames as fixes (Saga 40 step 8, D150): `xetal lint --fix` renames a mutable constant to lowerCamel and adds or drops a function's `!` at every binding and use in the file; a fix is now a list of edits made together, and the JSON's `fix` a list. Naming and effect findings sit at the name. Golden lint-fix-rename; eight lint goldens rebased for the new columns and the JSON.
- 16:00 `feat` `xetal lint --fix` refuses a file git could not restore, `--allow-dirty` to override, and `--format json` gives each finding's end (`end_line`, `end_col`) (Saga 40 step 8, D149). Golden lint-fix-dirty; lint-json rebased; lint-fix and lint-fix-unused pass `--allow-dirty`.
- 15:30 `feat` Name spans in Core (Saga 40 step 8, D152): lowering records where each binding's name is written (`Program::name_span`, `Program::param_span`); `unused-binding` points at the name and `xetal lint --fix` turns an unused local into `_ :=`. Golden lint-fix-unused; five lint goldens rebased for the new columns.
- 15:10 `design` Hygiene by choice (MC30 changed with the user; D151; X_eTaL-libraries ask X19): a name a macro writes stays as written, so anaphora come for free; a macro asks for a name of its own with the new hook `[]G_ENSYM "t"` (`g1:t`, numbered per file in expansion order); the call's text cannot bind a macro's declared anaphor (`error[shadows-anaphor]`). The automatic renaming, which guessed from bytes what a macro had copied and could rename a binder but not its reference, is gone. lib/Macros.xtlm's `t_wice<` uses `[]G_ENSYM` (its expansion unchanged); new `t_hree<` shows a name written as is.
- 15:00 `chore` Merged PRs #122 (int-condition, the first typed lint, Saga 40 step 6; docs/local-asks.md) and #123 (redundant-lambda exempts power, lanes/xasks step 1); the condition-in-tuple register entry renumbered D145 to D147.
- 14:00 `design` A `!` variable keeps the type of its first binding; a number's type is settled when its value must exist: at the top level at its line, in a function at each call; types are inferred and checked before the program runs, one body per function (lang-choices M5, decided with the user).
- 14:00 `docs` docs/local-asks.md: what an agent on the user's machine runs after merging a cloud lane PR (the checks the sandbox cannot run, pages, and the agentrail record of Saga 40, with each step's commit). `int-condition` is now suspicious and on by default (the user's choice, D145); lint-list and lint-int-condition rebased.
- 14:00 `design` A `!` variable keeps the type of its first binding; a number's type is settled when its value must exist: at the top level at its line, in a function at each call; types are inferred and checked before the program runs, one body per function (lang-choices M5, decided with the user).
- 13:30 `fix` A comparison's result inside a tuple (or a box) stays usable as a number after the tuple is bound at the top level (step 095, D145, X_eTaL-games' ask G19); the games' non-deterministic inference reproduced and planned as step 096 (ask G20).
- 13:30 `fix` A comparison's result inside a tuple (or a box) stays usable as a number after the tuple is bound at the top level (step 095, D147, X_eTaL-games' ask G19); the games' non-deterministic inference reproduced and planned as step 096 (ask G20).
- 13:00 `feat` The first typed lint (Saga 40 step 6, D145): `int-condition` (suspicious, on by default) warns on a guard whose condition type-checks as an Int (`t_ally v ? ...`), which fails at run time unless it is 1 or 0. Inference records guard conditions for `xetal_types::guard_types`; the typed lints run in a new crate xetal-typed, only when the program type-checks. Golden lint-int-condition; lint-list rebased.
- 12:30 `chore` Merged PR #121 (xetal lint --fix and --format json, Saga 40 step 7); the lane's Saga 40 section in plan.md kept as the PR wrote it. Pages rebuilt.
- 11:55 `fix` `redundant-lambda` no longer suggests quoting power: `'{ a b -> a ^ b }` was told "write `'^`" (and `--fix` wrote it), which is `error[bad-exponent]`, since a touching `^` is an exponent (D-6). Power has no quoted form, so the lambda stays (D146; X_eTaL-libraries ask X20). New lane lanes/xasks for asks from X_eTaL-libraries.
- 11:55 `fix` `redundant-lambda` no longer suggests quoting power: `'{ a b -> a ^ b }` was told "write `'^`" (and `--fix` wrote it), which is `error[bad-exponent]`, since a touching `^` is an exponent (D-6). Power has no quoted form, so the lambda stays (D146; X_eTaL-libraries ask X20). New lane lanes/xasks for asks from X_eTaL-libraries.
- 11:00 `plan` Spatial equations reviewed and planned (step 094): docs/research8.txt and docs/xetal-spatial-equations-plan.md committed; docs/spatial-equations-review.md finds the idea viable as a library with no compiler change (a 142-line proof of concept, docs/spatial-poc/, computes a CNN cross-correlation and its LaTeX from one macro call and matches an independent oracle), lists 21 corrections to the plan's snippets (its expected Fixture B output among them), the gaps, and seven language-change candidates left open for the user. Saga 41 (proposed) in docs/plan.md, its eight steps queued after step 095.
- 10:30 `feat` Fixes and JSON from `xetal lint` (Saga 40 step 7, D144): `xetal lint --fix FILE` rewrites the file with the fixes that can be made surely (a redundant lambda becomes its quoted name) and reports what is left; `--format json` writes each finding as one JSON object a line on stdout for editors. A lint pass attaches a fix with `Diagnostic::with_fix`; the driver checks it against the file as written. Goldens lint-json, lint-fix, lint-fix-expr.
- 10:00 `docs` The asks ledger gains X_eTaL-ML's M15 (a title for `xetal doc` sites) and M16 (matrix-product speed), both new.
- 09:30 `build` Python only through uv (asked by the user): `.python-version` (3.14) and `scripts/py`, which runs the repository's `.venv` (made by `uv venv`); every `python3` call in the gate, the justfile and the scripts goes through it, and the Python scripts' `#!` lines run `uv run`. A Homebrew upgrade had dropped `/opt/homebrew/bin/python3`, so the scripts fell back to macOS's Python 3.9 (no `tomllib`) and the gate failed.
- 09:00 `chore` Merged PR #120 (redundant-lambda, the first complexity lint, Saga 40 step 5). Pages rebuilt.

## 2026-10-11

- 11:00 `feat` `redundant-lambda` (Saga 40 step 5, D143): `xetal lint` warns on a lambda that only passes its arguments to a named function (`'{ x -> n_eg x }` is `'n_eg`, `'{ a b -> a + b }` is `'+`) or returns its argument (`'{ x -> x }` is `'i_d`); a definition by a lambda is not reported. New crate xetal-complexity. lib/Maybe's `o_r` and wordfreq use the names; the tour's quoted-lambda example is allowed. Golden lint-redundant; lint-list, lint-bang, lint-bang-pedantic and run-echo-tour rebased.
- 10:30 `fix` Notebook and Step read typed input in the live demo (step 093): they run a slice at a time as Run does, showing each statement before it runs and waiting at `[]R_EAD` for the line typed, so Mastermind and the TTTML game play under every button; the interim switch that turned them off for such programs is removed. Tests: xetal-play notebook_input (a program reading two lines; Mastermind fed two guesses).
- 10:00 `chore` Merged PRs #118 (Saga 29 proposal: records and choices, docs/adt.md, for review) and #119 (lint steps 2-4: run honors # lint:, unused-binding, the effect lints). Pages rebuilt.
- 01:30 `feat` The effect lints (Saga 40 step 4, D142): `missing-bang` warns on a function that calls `p_rint!`, `r_oll!` or another `!` function itself without `!` in its own name (one it is passed does not count); `needless-bang` (pedantic) on a `!` function that could have no effect. New crate xetal-bang; `Expr::children` in xetal-ir. Demo functions renamed to match (`u:a_sk!`, `u:s_teps!`, `u:l_oop!`, `u:f_rames!`, ...). Goldens lint-bang, lint-bang-pedantic.
- 00:30 `refactor` The repository lints clean (Saga 40 step 3a, D141): effect-only locals in five demos are `_ := p_rint! ...`; the parameters ignored on purpose (`K_`, Maybe's `n_othing` and `j_ust`, the tour's `k_eep`, two TTTML lambdas) say so with `# lint: allow unused-binding`; a test lints every library and demo and fails on a new finding. Golden run-echo-tour rebased (it shows the new comment).

## 2026-10-10

- 23:30 `feat` `unused-binding` and relaxed naming (Saga 40 step 3, D139, D140): `xetal lint` warns on a lambda parameter or local `:=` nothing uses (`_ :=`, `_r`/`_l` and top-level names exempt; a deliberate one takes `# lint: allow unused-binding`), and an effect-only local is told to write `_ :=`. The style guide's naming is advice (lang-choices 16, decided with the user): `function-name-case` is pedantic, off by default, and a combinator may carry a lowercase variant mark (`C_s`); `mutable-constant` stays on. Goldens lint-unused, lint-explain-unused, lint-pedantic new; five lint goldens rebased on purpose.
- 22:30 `feat` Run honors lint comments (Saga 40 step 2, D138, S12): `xetal run`, the REPL, the `--echo` notebook and the live demo no longer print a warning that a `# lint:` or `# lint-file:` comment allows, each warning judged by the comments of the file it is in, so a library can allow its own; a run still never fails on a lint (L7). Goldens lint-run-allow, lint-run-library-allow, lint-run-echo-allow.
- 18:30 `plan` docs/adt.md: how other languages do it, in full (choices in three tiers, from named numbers through closed enumerations stored as codes -- Ada, q, Julia, Dex -- to sum types; brands for one shape; named parts; tag-first tuples; rows or columns) and where X_eTaL could sit (A: macros only; B: one closed tag type and macros; C: records and sums built in, as Futhark and Dex); position A built as X_eTaL-libraries' macro-only Tags library, with its turtle demo and what it checks when.
- 17:20 `plan` docs/adt.md, a proposal for Saga 29 (lanes/adt step 1, nothing decided): records solved array first with what the language has -- an array and named positions for same-typed parts, a tuple with macro-written accessors for a state of different types, columns (an inverted table) for many values; type identity by a tag as the first part (a run-time tag now, perhaps a `[]T_AG` tag type later), the same tag type giving enumerations for `Color`, `Key` and text choices. Record syntax, constructors, declarations and matching not proposed. docs/plan.md's Saga 29 marked under review.
- 15:30 `chore` Merged PRs #116 (tuples released, Saga 39 step 8) and #117 (xetal lint, Saga 40 step 1); the linter's register entry renumbered D136 to D137.
- 14:45 `docs` Tuples released (Saga 39 step 8, D136): the language tour's section on tuples and patterns, the literate document docs/literate/tuples.org (an optimizer's state packed, then as a tuple; the Rosetta state before and after), Saga 29 replanned on these types (records as named tuples, then sums); the tuples lane archived.
- 12:00 `feat` A clippy-style linter (Saga 40 step 1, D137, S12): `xetal lint FILE` checks a program or library against a catalog of named lints in groups (correctness, suspicious, complexity, style, pedantic, deprecated), each with a default level and an `--explain` text; `-A`/`-W`/`-D` and `# lint:` / `# lint-file:` comments set levels, the narrowest scope and most specific name winning; denied findings fail the command. New lints `function-name-case`, `mutable-constant`, `upper-case-name` (pedantic) and `unknown-lint`, beside `shadows-builtin` and `deprecated-private`, which `xetal run` still prints unchanged. New component `lint` (xetal-linter); docs/lint.md; goldens lint-*.
- 09:00 `chore` Merged PR #115 (packed states become tuples, Saga 39 step 7); the names-bound-once register entry renumbered D134 to D135 (the lane took D134). Pages rebuilt.

## 2026-10-09

- 14:30 `refactor` Packed states become tuples (Saga 39 step 7, D134): the Rosetta stone's state machine is `(axes, pointer, clock)` with Int counts and steps instead of a 5 x 5 Float matrix (calls such as `(cm:TOP, 7) cm:c_hoose s`), and the Mandelbrot demo's state `(zr, zi, count)`; every claim, picture and position unchanged, six Rosetta goldens print the final state as a tuple.
- 18:40 `fix` The live demo turns Notebook and Step off, with a tooltip saying to use Run, for a program that reads the keyboard (`[]R_EAD`, `[]K_EY`, ...; decided from its tokens by `xetal_play::reads_input`): Mastermind and the TTTML game failed under Notebook at their first read. An interim fix asked for by the user; step 093 makes Notebook read input.
- 18:00 `docs` The yellow logo (step 092): the live demo's toolbar starts with it (15 columns wide, about three rows tall, its aspect kept) and the name in yellow, then Open and the buttons; the README's heading shows it at the same size.
- 15:30 `feat` A name is bound once (step 091, D135; M1 changed, M3, M4): binding a variable without `!` again in the same scope is `error[rebind]`; `_ := expr` discards a value; `[]E_X "a"` unbinds a name in the REPL and notebooks only. This repository migrated (TTTML, tttml-play, duck, cube, user-macros, three literate documents, two spec cases); the asks ledger tells the siblings how. The README says how names bind.
- 14:05 `docs` The logo in twelve colors, one per kind of repository (from the color-variations sheet): images/xetal-logo-yellow.png (base/core), green (games), violet (demos), red (extensions), blue (libraries), orange (GPU), aqua (FPGA), pink (tools), indigo (ML), mint (research), brown (examples), gray (documentation).
- 12:30 `chore` Merged PRs #113 (boxed tuples, Saga 39 step 5) and #114 (tuples in the tools, step 6). The live demo's and the Rosetta page's pages parts now track the Rust sources they compile (check-pages), so a language change rebuilds them; pages rebuilt (web, rosetta, doc, latex).
- 09:30 `feat` Tuples in the tools (Saga 39 step 6, D133): `xetal doc` lists a pattern's names with the right types (its hidden value was listed and the types shifted); `xetal type`, the renderers and their round trip, the live demo, the Emacs mode, the syntax poster and the reference show tuples and patterns, each pinned by a golden, test or doc example.
## 2026-10-08

- 21:50 `feat` Boxed tuples (Saga 39 step 5, D132): `e_nclose (1, 2.5)` is a `Box (Int, Float)`, `m_ap` of a function giving a tuple boxes each result, and `d_isclose` opens one; boxed tuples print in their boxes (tall ones on their lines) and compare with `m_atch`; unboxed arrays of tuples stay errors, each with a test.
- 17:40 `build` Why the gates were slow (step 090, D131): macOS scanned every new test binary before its first run (35 s each); with the session in an app exempted under Developer Tools a fresh binary starts in 0.04 s and the macro component check takes 87 s instead of 551 s. The affected gate skips Rust doc-tests (the full gate runs them) and runs the every-recipe smoke test only when the justfile changes. An affected gate with every check on: 674 s, from 66-73 minutes; without the smoke test about 2-3 minutes.
- 05:00 `design` Names are bound once (lang-choices M1 changed, M3, M4; decided with the user): rebinding a name without `!` in the same scope (top level, a lambda body with its parameters, a session) becomes an error; `_ := expr` discards; `[]E_X "a"` unbinds a name in an interactive session only. Queued as step 091 after a survey of 235 affected bindings here and in the siblings.
- 04:30 `fix` A file's header needs no blank line after it (step 089, D130; reported by X_eTaL-libraries, who had added one to 37 files): the top `##` block is the file's doc whatever follows it, and a `##` block that documents nothing now warns `doc-unattached` instead of vanishing. The doc site's side bar is alphabetical (directories, then files, case aside). Ask X18: a library that does not lex shows its own error instead of `library-exports-nothing`.
- 03:00 `feat` The doc site groups files by directory (step 088, D129, ask G18): a sidebar heading per directory relative to the documented files' common root, the search index and the used-at links name files by that relative path, so X_eTaL-games' eleven `play.xtl` are told apart.
- 02:00 `fix` The asks audit's small fixes (step 087, D128): `p_ower` with a condition as its count (G7); `run --context` reads standard input once (a session replays the lines its source read; D17); `xetal type`, `run` and `doc` see a library whose exports macros write (E7); `xetal-play`'s `add_library` and `expanded` for a page's own libraries (D16); the reference documents Float printing, `e_ncode` of negative numbers and reading to the end of input; `r_ecover<`'s doc shows recovering with a string. Asks D16, D17, E7, G7 landed.
- 01:10 `build` Merged PR #112 (a macro library's bare helpers warn `deprecated-private`, D127); its CHANGES and design.md conflicts with #111 (D126) resolved by keeping both. A local merge commit had kept the conflict markers (the merge helper was missing and the script went on); it was amended before any push. Now every gate runs `scripts/check-markers.sh` first, which fails on a conflict marker in any tracked or staged file and proves itself with `--self-test`. Pages rebuilt (System.xtlm changed: web, rosetta, literate, doc, latex).
- 00:30 `fix` After merging PR #111 (tuple patterns): the LaTeX renderer escapes the wildcard `_` (`\_`; KaTeX rejected `{_}`, so the gallery failed), and three sw-checklist failures fixed: xetal-types' `part` moved beside `tuple` (subscript.rs), xetal-core's binding rules and tuple-pattern lowering moved into a new `bind.rs`, xetal-syntax's `pattern` split (`parts`) and `pattern_binding` moved into stmt.rs.
- 00:10 `chore` Merged PR #111 (tuple patterns, Saga 39 step 4).
## 2026-10-07

- 23:55 `fix` A macro library's bare top-level helper warns `deprecated-private` too (PN2, D127), placed in the library; the standard System and Combinators macro libraries and userlibs/Repeat write their helpers `h:` (the system doc site's anchors follow). Asked by X_eTaL-libraries.
- 23:30 `feat` Tuple patterns (Saga 39 step 4, D126): `(w, m, v, k) := s` at the top level and in lambdas, pattern parameters `{ (w, k) -> ... }` and `{ (a, b) k -> ... }`, nested patterns and `_`; patterns desugar to projections in Core; size mismatches are type errors; macro hygiene and the shadowing warning see pattern names. Asks M13 (X_eTaL-ML) and D7 (X_eTaL-demos) landed: a step on a tuple state through `p_ower` takes the state apart.
- 21:20 `docs` Every bundled demo and library documented for the doc site (step 086): a `##` file header (what it is, how to run or import it), `###` sections, and a `##` block on every top-level definition, `h:` helpers too; libraries gain `## >>` examples that `xetal doc --test` runs (Combinators 14, TTTML 15, Turtle 4, Greetings and Hello one each); shell commands in doc comments are quoted, not backquoted, so they are not drawn as code. Code and output unchanged; goldens that print the sources rebased (run-echo, run-echo-tour, notebook-factorial, just-pp, just-run-flags, echo-untyped, macros-demo-expand, run-user-macros, cli-lex-file, run-fixed-point-typed's span, doc-json-library). Pages rebuilt.
- 21:10 `docs` The asks ledger refreshed (Saga 38 follow-up, the asks audit): 95 asks of seven sibling repositories, 50 added (X_eTaL-gpu as GPU1-GPU8 and X_eTaL-fpga as F1-F10 get sections; scripts/asks.py finds a sibling beside the given directory too), X5, D12 and G16 landed, E4 partly, the declines recorded with their reasons (TR4, B14, B16, T7/T4/D-10, A6), each planned ask naming its saga or step; 18 still new, needing a decision.
- 20:05 `fix` A compared value that also goes through an array built-in kept its `Eq a` when printed (`{ x y -> (r_ev x) i_ndexOf y } : Eq a => a -> a -> Int`): the hidden `Arr` class admits what `Eq` does and was counted as implying it (D124; found by X_eTaL-libraries' Strings types golden).
- 19:05 `build` sw-checklist runs in every gate, the sample gate too (it takes a fraction of a second), so a merged lane cannot leave a function or module over its limit; the README's notation table gains `m:w_hen<`, a macro library's export.
- 18:45 `docs` The documentation site covers every bundled demo, the Rosetta stone's files and userlibs/ (82 pages, was lib/, Life and TTTML), so each name shows whose it is (l: an export, h: a helper, u: a program's own); demos run --untyped are left out. `refactor`: xetal-types' `expr` split (the array and tuple arms into subscript.rs) to meet sw-checklist's 50 lines, after merging PR #109.
- 18:15 `docs` Private names documented (Saga 38 step 5): libraries.org and hello.org write helpers as `h:`; the asks ledger gains notices (`[[notice]]` in docs/asks.toml, printed after the summary by scripts/asks.py), the first telling the sibling repositories to migrate their bare library functions with `xetal migrate` (about 45 in five repositories); plan.md schedules PN2's error for after the next release.
- 17:55 `chore` Merged PR #109 (arrays and `Any`; tuples through `p_ower`, Saga 39 step 3); the private-names register entry renumbered D124 to D125, status.md regenerated.
- 17:45 `feat` Arrays and `Any` (Saga 39 step 3, D124): a type variable still means an array of any rank, so `r_ev (1, 2)` and `(1, 2) c_at 3` are type errors; a variable that may be a tuple prints `Any a` (`i_d`, `p_ower`, `c_ompose`, `s_wap`, the error quads, and lambdas that pass a value on); ask M13's tuple state runs through `p_ower`, and M13 joins docs/asks.toml.
- 17:40 `docs` The prefixes explained (Saga 38 step 5, in progress): the README's notation table gains `l:m_ean` and `h:j_oin`, with a paragraph on `u:` (the program's), `l:` (a library's export), `h:` (a helper, its file only), `m:` (a macro library's export) and an import's alias; the syntax poster's Definitions panel shows the four side by side.
- 17:10 `feat` Bare library functions deprecated, and `xetal migrate` (PN2, PN3, PN6, Saga 38 step 4, D125): a library's bare top-level function warns `deprecated-private` (helpers written `h:` and bare variables do not); `xetal migrate FILE` prints a library with its bare functions and their uses written `h:`, a lambda's own local of the same name left bare; a bare function in an app names both choices (`u:` or `h:`); lib/ (Geometry3D, Stats, Svg, TTTML, Turtle), userlibs/Greetings and rosetta's Stone migrated, and a test fails the gate on any library here that still warns.
- 16:45 `build` The LaTeX gallery skips a pending spec case whose source does not lex yet (as it does an error case), so the tuple cases still pending do not fail it; gallery rebuilt after merging PR #108.
- 16:35 `chore` Merged PR #108 (tuple values, Saga 39 step 2, with the decisions of step 1); PR #107 closed as superseded by it.
- 16:30 `feat` Tuple values (Saga 39 step 2, D123): `(1, 2.5)` is a tuple of type `(Int, Float)`, its parts evaluated right to left; printed on one line, or one block per part when a part is tall; `m_atch` compares tuples part by part (a class `Match` for it), `=` and arithmetic on a tuple are type errors; errors for a comma outside parentheses, an empty part and a record field `(w: 1)`.
- 15:40 `design` Tuples decided (Saga 39 step 1, D122): TU1-TU12 in lang-choices section 9d, every one as recommended in docs/tuples.md: `(w, m, v, k)`, types printed as written, patterns only (bindings and lambda parameters, nested, `_`), mismatches as type errors, `m_atch` only, boxed tuples only in arrays, the higher-order built-ins unchanged, `(w: ...)` kept for records; twenty spec cases in spec/tuples, nineteen pending. Four empty duplicate `9c` headings removed from lang-choices.
- 15:27 `feat` Importing a library that exports nothing is an error (PN4, Saga 38 step 3, D121): `library-exports-nothing`, at the import; the same file still runs as an app.
- 13:55 `plan` Saga 39, tuples (lanes/tuples): asked for by the user after X_eTaL-ML's ask M13 (train-live packs Adam's state into one vector because `p_ower` iterates one value) and X_eTaL-demos' D7; docs/tuples.md extended with the plan, twelve questions (TU1-TU12) with a recommendation each for step 1, and eight steps; Saga 29's tuple step moved there.
- 13:46 `feat` The `h:` namespace (Saga 38 step 2, D120): file-private definitions in apps and libraries, reserved as an alias, hidden with a library's internals so no importer can name them, left out of `xetal type` and marked not public by `xetal doc` (PN7); the tour and the hello document import Hello as `hi:` now.

- 12:31 `design` Private names decided (Saga 38 step 1): PN1-PN7 in lang-choices section 14 (`h:` file-private, never part of a file's interface; bare library functions deprecated; empty libraries an error), MC8 rows widened and added, three spec cases pending.

- 11:41 `plan` Saga 38, private names (the `h:` namespace, docs/private-names.md), first in the queue at the user's word; then from the asks audit of seven sibling repositories (82 asks): the ledger refresh, the small fixes it found, and the CLI as a library (E3).

- 11:40 `docs` Merged PR #105: docs/private-names.md, the plan for `h:` (file-private names, PN1-PN7), linked from the README.

## 2026-10-06

- 13:52 `build` Merged PRs #103 (rosetta: the tour's mode shown as a badge; a page opened from a link tours) and #104 (rustfmt of a test).

- 13:30 `fix` The tour's mode is visible (a badge: touring, holding, paused with the axes named; the program prints `mode` lines) and a page opened from a link tours (`key r` after the opening choices resumes at once; a choice had paused every axis); D118.
- 13:01 `build` Merged PR #102 (rosetta: the tour for top, for idiom, for bottom; face transforms rounded, which ends the cross-machine golden churn); the gates entry is D117.

- 12:30 `fix` The tour is `for top, for idiom, for bottom`: the bottom sweeps the other languages, the stone rolls to the next idiom, and the top advances only after every idiom (the user: no pair twice within minutes); the tour starts at its beginning; face transforms rounded to a thousandth so the pictures agree across machines; the literate tour table re-recorded; D116.
- 12:02 `build` Merged PR #101 (rosetta: the lists alphabetical, rosetta-check keeps them so); the gates entry is D117.

- 11:50 `fix` The stone's lists are alphabetical: both axes of the data sorted by display name, and rosetta-check fails on any pair out of order (the user); D115.
- 11:33 `build` Merged the rest of PR #100 (its branch had grown: Dyalog APL dropped from the stone, the APL column is GNU APL; the goldens as the lane rebased them); the gates entry is D117.

- 11:21 `build` Merged PR #100 (rosetta: the BQN and Uiua cells run in their own interpreters, Uiua and APL2 corrected); rosetta-run joins the sample gate's parallel group; the gates entry is D117.
- 11:20 `docs` Dyalog APL dropped from the stone entirely and the APL column labeled GNU APL (the user; a vetted idiom set with three K dialects and no Dyalog is coming); six languages now; D114.
- 10:50 `test` The stone's BQN and Uiua cells run in their own interpreters (`scripts/rosetta-run.py`, 44 cells, outputs recorded in the data; `scripts/install-array-langs.sh` builds CBQN and Uiua 0.19.1 under tools/bin); seven Uiua cells corrected against 0.19.1 (deprecated each, flip and duplicate; indexin and memberof take the array first; the conditional; no recur), APL2's count is IBM's `Ã/â´V`; D111.
- 10:50 `test` The stone's BQN and Uiua cells run in their own interpreters (`scripts/rosetta-run.py`, 44 cells, outputs recorded in the data; `scripts/install-array-langs.sh` builds CBQN and Uiua 0.19.1 under tools/bin); seven Uiua cells corrected against 0.19.1 (deprecated each, flip and duplicate; indexin and memberof take the array first; the conditional; no recur), APL2's count is IBM's `Ã/â´V`; D113.
- 09:36 `build` A trunk serve left from 2026-10-03 had been rebuilding the live demo on every change for three days, holding the cargo lock: found and stopped; `scripts/check-busy.sh` now runs first in the gate and in `just pages` and fails on a trunk serve or a foreign cargo, `just stop-serve` stops one; a data-or-documents-only change gets pages and a push, no gate (CLAUDE.md).
- 09:33 `build` Merged PR #95 (web: the worker is never served stale, a build id on its files; its entry D112); the web and rosetta pages parts rebuilt.
- 09:26 `build` Merged PRs #96 (rosetta lane: the stone released: literate document, pinned views, the lane archived), #97 (the footer, the space bar), #98 (zoom, full screen, a slower tour, the data reviewed) and #99 (the K column is ngn/k); the three Rosetta goldens rebased on purpose (the label, and the slower tour's positions at the same ticks); literate.sh runs named documents, in parallel; the gates entry is D117.
- 09:26 `build` Merged PRs #96 (rosetta lane: the stone released: literate document, pinned views, the lane archived), #97 (the footer, the space bar), #98 (zoom, full screen, a slower tour, the data reviewed) and #99 (the K column is ngn/k); the three Rosetta goldens rebased on purpose (the label, and the slower tour's positions at the same ticks); literate.sh runs named documents, in parallel; the gates entry is D111.
- 09:00 `fix` The stone after the user's hands-on hour: zoom buttons and full screen; the tour dwells 5 s and waits 20 s after a touch, the space bar pauses it whole; the lists and address follow the faces (printed when a turn lands); the data reviewed cell by cell (APL2's anonymous function and K's swap are honest nones; K's shape, inner and member, Uiua's swap and conditional corrected); D110.
- 08:30 `fix` The worker is never served stale (the user, right after a deploy: `v:s_ized is not defined`): the page creates the worker through a blob script whose file URLs carry a build id, since trunk leaves the worker's files unhashed and GitHub Pages caches them for ten minutes; D107.



- 08:11 `build` Merged PR #94 (rosetta lane: the trap idiom in X_eTaL, text that fits its face); the register's D103-D106 as the lane numbered them; pages/ rebuilt.

- 09:19 `build` The gate in three sizes (D117; the user: merges took 10-45 minutes): `just gate` is the sample gate, the end-to-end checks run in parallel (goldens now parallel too, 46 s to 15 s), 28 seconds; `--affected` adds what the change touches; `--full` is nightly (scripts/nightly.sh, a launchd job, an issue on failure). The literate check runs every document at once.
- 09:05 `docs` The K column is named ngn/k (the user: its idioms are that dialect's), on the stone, in docs/idioms.md and the README.
- 09:00 `fix` The stone after the user's hands-on hour: zoom buttons and full screen; the tour dwells 5 s and waits 20 s after a touch, the space bar pauses it whole; the lists and address follow the faces (printed when a turn lands); the data reviewed cell by cell (APL2's anonymous function and K's swap are honest nones; K's shape, inner and member, Uiua's swap and conditional corrected); D110.
- 08:50 `docs` The Rosetta stone released (rosetta lane step 16): the literate document docs/literate/rosetta.org (geometry, carousels, quarter turn, state machine, attract tour, with pictures), goldens for the three views (front, angled, mid-tumble) and their screenshot in the README, the lane's frictions in docs/dogfooding.md, Saga 34 done in docs/plan.md, the lane archived; scripts/literate.sh runs only the documents named (the fast gate passes the changed ones); D108.
- 08:45 `fix` The stone's page has the site's footer and the live demo links to the stone (`footer_at`); the space bar pauses again (`key` and two spaces parsed as the space key, `key Space` too, scripted lines keep trailing spaces; the user, on the live page); D109.
- 08:39 `feat` The primitives that make empty arrays keep their argument's kind (T9, Saga 20 step 2, D107): reshape, take, drop, select, replicate, catenate, ravel, first, partition, reverse and rotate, `e_ach` and `t_able`; `0 t_ake "abc"` now displays as empty text. The live demo's service worker revalidates every request (`cache: "no-cache"`), so a new build is seen at once although GitHub Pages caches for ten minutes and the worker's files carry no hash.
- 08:30 `fix` The stone's faces after the user's second note (rosetta lane step 15): the trap idiom shows the error-handling macros (`t_ry<`, `r_ecover<`) in the data, docs/idioms.md and the spec case; long code split in two lines and shrunk to fit, notes wrapped, text only on faces toward the viewer (`st:f_acing`), the view tilted to 22 degrees; `v:s_ized` in Svg; D106.
- 08:11 `build` Merged PR #94 (rosetta lane: the trap idiom in X_eTaL, text that fits its face); the register's D103-D106 as the lane numbered them; pages/ rebuilt.
- 08:05 `perf` The Rosetta stone's frame measured (rosetta lane step 14): update 0.2 ms, scene 0.5 ms, SVG 34 ms, the frame 37 ms against 33 on the release CLI; `v:e_scape` (a lambda per character) was the cost, and one X_eTaL change (text without specials passes through) makes the frame 16 ms; three bench programs; the rest recorded as Saga 30's measured case; D104; docs/speed.md.
- 08:05 `perf` The Rosetta stone's frame measured (rosetta lane step 14): update 0.2 ms, scene 0.5 ms, SVG 34 ms, the frame 37 ms against 33 on the release CLI; `v:e_scape` (a lambda per character) was the cost, and one X_eTaL change (text without specials passes through) makes the frame 16 ms; three bench programs; the rest recorded as Saga 30's measured case; D105; docs/speed.md.
- 07:53 `build` Merged PRs #92 (rosetta: the page after its first viewing: keys on load, the address read as well as written, closed halves, bold code) and #93 (rosetta lane: the stone's frame measured and under budget); the empty-kind entry is D103; pages/ rebuilt (the Rosetta page included).
- 07:40 `fix` The Rosetta page after its first viewing (the user): keys heard on the window (no focus needed), the address bar's choices sent once the program waits (they were posted before the worker had the program, and lost); the halves are closed boxes with labeled caps in place of an open drum behind two rings (the open box and the planes sticking out whenever a half stood turned); code bold, black and a tenth of the face high on near-white faces, cells without spans colored by guessed classes (digits, names, glyphs), the view closer (zoom 112); D103. Golden run-rosetta-stone rebased on purpose.
- 07:40 `fix` The Rosetta page after its first viewing (the user): keys heard on the window (no focus needed), the address bar's choices sent once the program waits (they were posted before the worker had the program, and lost); the halves are closed boxes with labeled caps in place of an open drum behind two rings (the open box and the planes sticking out whenever a half stood turned); code bold, black and a tenth of the face high on near-white faces, cells without spans colored by guessed classes (digits, names, glyphs), the view closer (zoom 112); D104. Golden run-rosetta-stone rebased on purpose.
- 07:28 `build` Merged PR #91 (rosetta lane: docs/idioms.md generated from the stone's data); the empty-kind entry is D103.
- 06:57 `feat` An array remembers the kind of its items when empty (T9, Saga 20 step 1, D103; X_eTaL-libraries' ask X5): `xetal_array::Kind`, set to Char by `""`, so `d_isplay ""` draws the plain bottom line and `0 r_eshape 1` the numbers mark; the primitives that make empty arrays keep the kind in step 2 (two pending spec cases).

## 2026-10-05

- 19:11 `feat` docs/idioms.md generated from the stone's data (rosetta lane step 13): `scripts/idioms.py` (`just idioms`) expands the marker of docs/idioms.template.md into the array table (now with K and Uiua), ASCII through entities; the gate checks it is current; BQN's transpose note moved out of its source; D102.
- 18:10 `feat` The Rosetta stone's page (rosetta lane step 12): a new component `rosetta` (Yew) around the live demo's worker, the program and its files in the request, frames replacing one another (`frames`, `Event::Frame`), pointer, keys, ticks and the three lists as events (`choose`, a new kind), the position read back for the lists and the address bar, reduced motion honored; built to pages/rosetta/ by `just pages`; linked from the README and the live demo's Help; D100.
- 18:06 `build` Merged PR #90 (rosetta lane: the stone's page, a component of its own built by trunk); it is the sixth pages part, rosetta (pages/rosetta/), rebuilt when its programs, libraries or data change; the fast gate checks the browser build when web's or rosetta's own files change.
- 17:10 `feat` Faces (rosetta lane step 11, RS5 decided with the user): `[]V_IEW` (source as decorated runs with their classes, a new crate xetal-source over xetal-view); `v:s_pan`, `v:m_arkup` in Svg; X_eTaL cells colored by their own classes, other cells by optional spans in data.toml, titles and results laid out on the faces, a caption with the idiom's name; D99.
- 16:53 `build` Merged PR #89 (rosetta lane: faces, code colored by its own classes, RS5); the pages entry is D101 (the lane took D99 and D100).
- 16:40 `build` Merged PRs #86, #87 and #88 (rosetta lane: the axes and the event loop, the pointer, attract mode); the pages entry renumbered D100.
- 16:30 `feat` Attract mode (rosetta lane step 10): the nested traversal (the bottom ring every dwell of 3 s; the top ring with it after a sweep; the drum after the top sweeps: the tumble), paused by any touch for 8 s, the pace as data in Comparison.xtl; D98; 36 transition claims; golden run-rosetta-attract.
- 15:59 `build` Pages in parts and a lighter fast gate (D101; the user, after a 41-minute merge): `just pages` rebuilds only the parts whose inputs changed (live demo, literate HTML, doc site, poster, LaTeX gallery; one hash each in pages/INPUTS; `--all` rebuilds everything); the fast gate only compiles a component that merely depends on a change and always runs the spec cases, and a change to its own scripts no longer re-checks every component (a probe: a change to base now takes about eight minutes). The just-list golden rewritten on purpose.
- 15:50 `feat` The pointer (rosetta lane step 9): drags in Comparison.xtl as state transitions (a sideways drag turns the half under it, an up-or-down drag rolls the drum, the axis decided by the first real move and paused; release snaps to the nearest face, a flick carries one further; a press without movement is a click that pauses or resumes the half); D97; 26 transition claims; golden run-rosetta-drag.
- 15:10 `feat` The axes (rosetta lane step 8): `demos/rosetta/Comparison.xtl`, the stone's state machine (steps are the truth, angles ease on ticks; step, choose the short way, pause; the rings never coincide; `u_pdate` over events), `rosetta.xtl` as the event loop with keys, the Stone drawing quarter turns so the rings always stand at the front; D96; goldens run-rosetta-transitions (thirteen claims), run-rosetta-keys; rosetta-check runs the libraries' doc examples.
- 14:40 `docs` docs/literate/finnapl-idioms.org (the user's): twenty FinnAPL idioms, each APL line beside X_eTaL that runs, its results recorded; published as pages/literate/finnapl-idioms.html and listed in the literate index, which also gains the macros document it was missing.
- 13:30 `feat` The split face (rosetta lane step 7): `demos/rosetta/Stone.xtl` (the drum of idioms and the two rings of languages as square prisms sharing one place, painted far to near) and `demos/rosetta/rosetta.xtl` reading data.toml into aligned arrays and drawing the stone at rest and turning; `v:m_atrix` in Svg puts text on a face; the data's names are now aligned lists and `input` is per cell (RS3 refined); D95; golden run-rosetta-stone (the live demo gets it with its page, step 12).
- 13:24 `build` Merged PRs #84 (rosetta lane: tables from TOML, `[]L_IST` and `[]T_ABLE`) and #85 (rosetta lane: the split face); `Wants::of` kept where the lane's older copy differed; pages/ rebuilt.
- 12:50 `feat` Tables from TOML, RS2 (rosetta lane step 6): `"file" []L_IST "name"` and `("file" "name") []T_ABLE ("rows" "cols")` in a new crate xetal-table (strings only, errors name the file and key); `demos/rosetta/data.toml` filled with the 31 idioms of docs/idioms.md across seven languages (K and Uiua added for review); `just rosetta-check` runs every X_eTaL cell, and the gate runs it; D94; goldens run-table, run-table-errors.
- 12:30 `feat` Events from the host, RS1 (rosetta lane step 5): `[]E_VENT @ : Unit -> Event` with `[]E_KIND`, `[]E_AT`, `[]E_KEY`; one line per event through the queue `[]K_EY` uses; `xetal run --events FILE` (or standard input), `end` at the end of input; the live demo gives a tick per wait and `key NAME`; D93; goldens run-events, run-events-bad.
- 11:59 `build` Merged PR #83 (rosetta lane: events from the host, `[]E_VENT` and its readers; its quad dispatch joined with the warning's by hand).
- 11:50 `feat` `demos/rosetta/cube.xtl` (rosetta lane step 4, the review point): a cube turning in space from Geometry3D and Svg, 12 wireframe then 12 shaded frames (faces far to near, Lambert shading from outward normals), shown with `[]S_HOW`; listed in the live demo; golden run-rosetta-cube (a frame as written); `v:r_gb` added to Svg; Geometry3D's viewer convention fixed (the viewer is up the z axis, so `o_rder` paints ascending z).
- 11:36 `build` Merged PRs #81 (rosetta lane: lib/Svg.xtl) and #82 (rosetta lane: the turning cube, demos/rosetta/cube.xtl, the review point); the lane's own files taken as its newest; pages/ rebuilt.
- 11:10 `feat` `lib/Svg.xtl` (rosetta lane step 3): pictures as SVG text written by the library (`p_olygon`, `p_olyline`, `t_ext`, `g_roup`, `c_lip`/`c_lipped`, `g_radient`, `p_icture`/`p_ictureWith`, the attributes `a_ttr`, `a_t`, `f_ill`, `s_troke`, `t_ranslate`, `r_otate`, `s_cale`, `e_scape`); 34 doc examples; spec integration/svg (a square from Geometry3D drawn); golden type-svg; README lists it.
- 10:40 `feat` `lib/Geometry3D.xtl` (rosetta lane step 2): points as a 3-row matrix, `r_otX`/`r_otY`/`r_otZ` rotation matrices, `t_urn` (one inner product), `p_roject` (perspective to the 2 rows `[]P_ATH` draws), `f_ar` and `o_rder` (faces far to near for painting), `c_ube`, `c_ubeFaces`, `f_ace`, `s_olid`; 22 doc examples run by the gate; spec integration/geometry3d; golden type-geometry3d; README lists it.
- 10:10 `design` The Rosetta stone's host boundary decided with the user (lang-choices 9c, RS1-RS4; D92): `[]E_VENT` as a typed Event through the line queue (`xetal run --events FILE`), `[]L_IST` and `[]T_ABLE` for strings-only TOML tables with the axes named in the call, the data file's schema, the first data; `demos/rosetta/data.toml` begun.
- 10:04 `build` Merged PRs #79 (rosetta lane: the host boundary decided, RS1-RS4) and #80 (rosetta lane: lib/Geometry3D.xtl); pages/ rebuilt.
- 09:40 `build` Merged PR #78 (errors lane: the error macros `t_ry<`, `c_atch<`, `f_inally<` and the outcomes, ER4); pages/ rebuilt.
- 09:40 `feat` The error macros, ER4 (errors lane step 4): `t_ry<`, `c_atch<`, `f_inally<`, `r_ecover<`, `r_etry<`, `h_alt<`, `c_ontinue<` in System.xtlm over the built-ins of ER1-ER3, the error named `e` in a handler; doc examples run by the gate; spec macros/try, catch, catch-halts, finally, retry-halt-continue, reject-try-at, reject-retry-text; the system-library-types and doc-site-system goldens rebased for the new entries.
- 08:55 `build` Merged PRs #76 (errors lane: the warning, `[]W_ARN` and `[]C_ONTINUE`, ER3) and #77 (plan: the Rosetta stone, docs/rosetta.md, Sagas 34-37).
- 08:40 `feat` The warning, ER3 (errors lane step 3, decided with the user: form A, `[]W_ARN`): `default []W_ARN "code" "message"` raises resumably with the value to go on with; a handler answering `[]C_ONTINUE e` makes the program go on from the warning, with the handler running before any cleanup unwinds; `[]H_ALT` passes a warning outward still resumable; continuing a signal is error[not-resumable]. D90; spec eval/warn*, reject-continue-signal, reject-warn-type.
- 08:38 `docs` The higher-order speed regression is closed (Saga 30 step 5; asks D11 and M3 landed): docs/speed.md has the costs per operand call before and after, bench/inner.xtl 8.3 s to 0.81 s, and X_eTaL-demos' own measurements against its baseline from before the regression (`t_able` 82% faster, `i_nner` 86%, nothing slower); the benchmark baseline tightened to the faster of the old and new times. The fast gate tests, rather than lints again, a component whose lock file alone changed.
- 07:02 `build` Merged PR #75 (`just check-live`); its first real run: all 35 github.io links in the six READMEs serve a page. The deployed live demo checked in a browser: a macro library (Combinators.xtlm) shows its macros' types.
- 02:00 `build` `just check-live` (scripts/check-live.py): every github.io link in the six repositories' READMEs fetched; a link fails on a non-200, GitHub's no-site page, or a non-HTML answer; exit status the number of failures (the user, after the siblings' Pages were rebuilt).
- 01:50 `feat` Catching errors (errors lane step 2, ER2, D89; ask X3, catch): `'body []T_RAP 'handler` runs the body and, on an error, the handler, which answers `[]R_ECOVER v`, `[]R_ETRY e` or `[]H_ALT e` (typed: `Outcome a`, `Error` read by `[]E_CODE`, `[]E_MESSAGE`, `[]E_WHERE`); `'body []E_NSURE 'cleanup` always runs the cleanup; the step evaluator unwinds to the nearest trap.
- 01:43 `build` Merged PR #74 (errors lane: catching errors, `[]T_RAP` and `[]E_NSURE`, ER2; its register entry renumbered D89).
- 01:12 `fix` American spellings only (D88; the user): `scripts/check-spelling.py` (X_eTaL-demos' checker, with a self-test; URLs skipped, the plural "analyses" allowed) is in the gate, and the 107 British forms the audit found are fixed in docs, comments, identifiers, demos, literate documents, the reference and the Emacs mode; links keep their addresses. CLAUDE.md records the rule. pages/ rebuilt.
- 00:55 `build` The gate is fast by default (D87; the user, after 20-minute gates on every merge): `scripts/gate.sh` checks the components whose files changed, tests the ones that depend on them, skips the rest, and runs the slower document checks only when their inputs changed (`scripts/affected.py` plans it, measured from the merge base with origin/main); `just gate --full` runs everything, between features and before a release; each longer step prints its time. The just-list golden rewritten on purpose.
- 00:19 `build` Merged PRs #72 (errors lane: `[]S_IGNAL`, an error of one's own, ER1; its quad dispatch and tests joined with the clock's by hand; register entry D86) and #73 (macros lane: the Saga 19 retrospective, the lane archived); pages/ rebuilt.

## 2026-10-04

- 23:40 `feat` `[]S_IGNAL` (errors lane step 1, ER1, D86; X_eTaL-libraries' ask X3, raise): `"code" []S_IGNAL "message"` stops with an error of one's own, reported at the call with exit status 1; a code is spelled as xetal's own.
- 23:25 `fix` The live demo checks a macro library as one: opening Combinators.xtlm (or any `.xtlm`) showed `misdefined-macro` in the Types pane, because the page checked every text as `main.xtl`; `xetal_program::name_for` now names a text by what it defines (`m:` macros a macro library, `s:` the system macros), so each macro's type is shown as `xetal type` gives it.
- 23:10 `release` Macros lane closed (Saga 19): retrospective in plan.md, the lane's saga archived.
- 22:55 `feat` `xetal doc` shows `u_se<` (macros lane): the built-in macro declared in System.xtlm is an item of the system macros page (kind built-in macro, its type, its `##` doc and examples, which `xetal doc --test` runs); golden doc-site-system rebased on purpose (D85).
- 22:24 `build` Merged PRs #69 (quads lane: the clock, `[]TS` and `[]D_L`; its register entry renumbered D84) and #70 (macros lane: Mastermind's messages with `f_ormat<`); pages/ rebuilt.
- 22:10 `feat` The clock (quads lane step 2, D84; asks X4 and E4 landed): `[]TS`, the local time stamp, and `[]D_L`, a delay giving the seconds waited, through the host's clock (`xetal-clock`; the live demo's worker installs the browser's).
- 22:07 `build` Merged PRs #65 and #68 (macros lane: user macro libraries in the live demo, `s:u_se< ::` in System.xtlm) and #66 and #67 (doc lane: search by name and type, pages/doc); lib/Stats.xtl keeps both its demo-subset note and the doc lane's `##` comments; the doc-json-library golden rewritten on purpose; pages/ rebuilt.
- 22:06 `refactor` Retrofit (macros lane step 24): Mastermind's interactive game builds its four messages with `f_ormat<` (`@ f_ormat< "guess {n} (four digits, 1 to 6):"`) instead of `c_at` chains with `f_ormat`; output unchanged (golden run-classics-mastermind-play as before). Other programs read as well as they are; long aliases and other macros left where they are.
- 22:03 `docs` docs/vendoring.md: how a downstream repository uses X_eTaL without tracking a copy: one tracked line (XETAL_COMMIT, the known-good commit), a clone in a gitignored work directory checked out at that commit, a release build, and a symlink bin/xetal to the fresh binary; the script, recipes, crate paths, moving to a newer commit, and replacing a tracked vendor/xetal. The script was run as written in a scratch repository. Replaces the released-binary plan (Saga 32 step 7).
- 21:58 `docs` `u_se<` documented in lib/System.xtlm (macros lane step 23): a `##` block above the signature line `s:u_se< :: Char -> Char -> Unit`, the first use of `::` (T4), admitted only there to declare a built-in system macro; its type is checked, and `xetal_macro::system_signatures()` gives it to the doc model; elsewhere `::` is still refused (MC21 completed, D75).
- 21:58 `docs` `u_se<` documented in lib/System.xtlm (macros lane step 23): a `##` block above the signature line `s:u_se< :: Char -> Char -> Unit`, the first use of `::` (T4), admitted only there to declare a built-in system macro; its type is checked, and `xetal_macro::system_signatures()` gives it to the doc model; elsewhere `::` is still refused (MC21 completed, D79).
- 21:44 `build` Merged PRs #62 (plan: cross-references for every repository, Saga 32 step 7; rustdoc becomes step 8), #63 (decisions ER1-ER4, S11; Sagas 21 and 33 planned) and #64 (doc lane: macro expansions in place, example links); pages/ rebuilt.
- 21:34 `demo` A macro library of your own (macros lane step 22): `userlibs/Repeat.xtlm` (`r:t_imes<`, statements written as many times as asked) and `demos/user-macros.xtl`; in the live demo `Repeat.xtlm` is among your files and Open lists the standard macro libraries (System, Macros, Combinators) (D74).
- 21:34 `demo` A macro library of your own (macros lane step 22): `userlibs/Repeat.xtlm` (`r:t_imes<`, statements written as many times as asked) and `demos/user-macros.xtl`; in the live demo `Repeat.xtlm` is among your files and Open lists the standard macro libraries (System, Macros, Combinators) (D78).
- 21:05 `design` Errors of one's own decided with the user (ER1-ER4: `[]S_IGNAL`; a typed trap built-in whose handler recovers, retries, halts or continues, typed; a cleanup; `t_ry<`/`c_atch<`/`f_inally<` and friends as System.xtlm macros) and unit tests (S11: `## @test` tags, unknown tags an error; `xetal test`; Check split into a standard assertion library and X_eTaL-libraries' xetalunit); Saga 21 replanned, Saga 33 planned.
- 20:45 `plan` Doc lane step 7, doc-everywhere (the user): a cross-reference site for every library, app and demo here and in each sibling repository, each repository with its own index and this one with an uber index; how the siblings vendor xetal to be settled.
- 20:34 `build` Merged PRs #59 and #60 (macros lane: the user's macro decisions, `@` parameters, `t_odo<`, automatic hygiene) and #61 (quads lane: `[]A`, `[]D`, `[]AV`, `[]IO`, `[]U_CS`, `[]U_CHAR`; its system-name case joined with hygiene's fresh names in xetal-core by hand); register entries renumbered (decisions D76, hygiene D77, Combinators D59 once); lib/Stats.xtl says it is a demo subset of X_eTaL-libraries' Statistics; pages/ rebuilt.
- 20:20 `feat` System values and character codes (quads lane step 1, QD7, D75; X_eTaL-libraries' ask X4): `[]A`, `[]D`, `[]AV`, `[]IO` as values read where they are used, `[]U_CS` (characters to codes) and `[]U_CHAR` (codes to characters), one static type each.
- 20:15 `feat` Hygienic macros (macros lane step 21): names a macro binds around the text of its call are renamed to fresh `g1:` names (numbered in expansion order, shown by `xetal expand`), names it declares with `## binds: it` stay for anaphoric macros; `g1:` is reserved; examples `x:t_wice<` and `x:w_ith<` in lib/Macros.xtlm, which now has `##` doc comments; every earlier expansion unchanged (MC30, D73).
- 20:15 `feat` Hygienic macros (macros lane step 21): names a macro binds around the text of its call are renamed to fresh `g1:` names (numbered in expansion order, shown by `xetal expand`), names it declares with `## binds: it` stay for anaphoric macros; `g1:` is reserved; examples `x:t_wice<` and `x:w_ith<` in lib/Macros.xtlm, which now has `##` doc comments; every earlier expansion unchanged (MC30, D77).
- 19:10 `docs` The library documentation released (doc lane step 6, D83): `just doc` (and `just pages`) builds `pages/doc` with `xetal doc`: every standard library and macro library, System.xtlm, the built-ins (described from the reference) and Life and the TTTML game to read from the top down, searchable; `xetal doc --out DIR FILE MORE...` makes one site of several files; linked from the README (with a section on documenting your own code), docs/reference.md and the live demo's Help; Stats and Maybe documented with `##`, `###` and examples the gate runs.
- 18:20 `feat` Searching the docs (doc lane step 5, D82): every page of `xetal doc --out` has a search box: by name (`mean` finds `l:m_ean`) or by type, Hoogle-like (`Num a => a -> a -> a` finds `+`, `m_ax` ...), over the program, its libraries and the built-ins; an index written by Rust and a plain script, no build tooling. New component `components/docsearch`.
- 17:30 `feat` Macro expansions in the docs (doc lane step 4, D81): `xetal doc --out` shows each macro call's expansion in place, collapsed under its line and under its item's source, the macro linked to its definition (its `.xtlm` or System.xtlm) and the text drawn decorated with its names linked, nested expansions inside to their depth; a name used inside a macro's argument counts as a use; `## binds: it` is a field of a macro's item; an example importing a library (S10) links its names in the examples after it (the doc-site-links golden regains them). `--json` gains each file's expansions and each item's binds. New component `components/docexpand`; `xetal-program`'s `Running` and `xetal-expand`'s `calls` made public.
- 16:30 `feat` The user's macro decisions (macros lane step 20): `@` may stand among lambda parameters for a side that takes nothing (L6 extended: `{ @ r -> ... }`, typed Unit), used throughout System.xtlm; `d_bg<` is hygienic (`{ v -> ...; v } (expr)`); `@ t_odo< "what"` stops with `not yet implemented: what`; MC14-MC17, MC23, MC25, `c_fg<` as an Int and the `[]R_EJECT` shape recorded as decided (D59).
- 16:30 `feat` The user's macro decisions (macros lane step 20): `@` may stand among lambda parameters for a side that takes nothing (L6 extended: `{ @ r -> ... }`, typed Unit), used throughout System.xtlm; `d_bg<` is hygienic (`{ v -> ...; v } (expr)`); `@ t_odo< "what"` stops with `not yet implemented: what`; MC14-MC17, MC23, MC25, `c_fg<` as an Int and the `[]R_EJECT` shape recorded as decided (D76).
- 16:28 `build` Merged PRs #55 (doc lane: the static site, `xetal doc --out DIR`), #56 (decode lane: `d_ecode` on any numbers, B18) and #57 (macros lane: Combinators.xtlm) and #58 (`xetal doc --test`, S10; its `--test` joined with the site's `--out` by hand, the doc-needs-json and doc-site-links goldens rewritten on purpose); Combinators' register entry renumbered D59; pages/ rebuilt.
- 16:05 `feat` `xetal doc --test` (doc lane step 2, S10, D74): runs a file's `## >>` examples, each doc block one session, and compares what each prints with the output shown (`error[code]` lines by code), reported like `cargo test`; the gate runs it over lib/ (System.xtlm's 12 examples pass). Library examples import the library themselves, as a reader would.
- 15:40 `feat` Combinators.xtlm (macros lane step 19): `c:Y_<` ties the recursive knot when the program is expanded (the self parameter replaced by the name defined) and `c:B_<` writes the Bluebird in place, beside Combinators.xtl under one alias; the fibonacci demo's fifth way, its golden rebased on purpose; timed against `c:Y_` (no faster: 0.43 s against 0.39 s for fib 25) (CB5, D58).
- 15:40 `feat` Combinators.xtlm (macros lane step 19): `c:Y_<` ties the recursive knot when the program is expanded (the self parameter replaced by the name defined) and `c:B_<` writes the Bluebird in place, beside Combinators.xtl under one alias; the fibonacci demo's fifth way, its golden rebased on purpose; timed against `c:Y_` (no faster: 0.43 s against 0.39 s for fib 25) (CB5, D59).
- 15:40 `feat` `xetal doc --out DIR` (doc lane step 2, D80): the documentation as a static site written by Rust: an index of files and items, the built-ins, a page per file (doc, imports, `###` sections with a table of contents, each item with its type, doc prose, `## >>` examples as a session, source drawn decorated and where it is used) and a source page per file with numbered lines; every name linked to what it names (an item, an alias's export, a system macro, a built-in; parameters and locals left alone); light and dark styles. The model gains each file's imports (JSON goldens rebased on purpose).
- 15:30 `build` Performance regression gates (Saga 30 step 4, D58): `just bench-check` times every program in bench/ against this machine's baseline (bench/baseline/HOST.tsv) and fails past 15% (and 15 ms) slower, `just bench-bless` records a baseline (a slowdown needs the user's approval); new benchmarks for each and table with a lambda, a small matrix product and transpose; the check joins the release checklist. Also `just serve` moves to port 8490 (one port per repository, so demos of different repositories run side by side); the just-list golden rebased on purpose.
- 15:25 `feat` `d_ecode` on any numbers (B18, D73; X_eTaL-libraries' ask X9 for Polynomials): Horner's rule on Floats as on Ints, so `x d_ecode r_ev c` evaluates a polynomial (`2.0 d_ecode 3 -2 1` is `9.0`); an Int variable with Float digits is a type error; `e_ncode` stays Int.
- 14:43 `build` Merged PRs #48-#53 in order (macros lane steps 9-18: `l_ine<`, `f_ile<`, `i_nclude<`, `c_fg<`, `e_rror<`, `d_bg<`, `a_ssert<`, `f_ormat<`, `p_anic<`, the system macros' release) and PR #54 (doc lane step 1, `xetal doc --json`); the panic entry renumbered D57 (D70 is the status table); pages/ rebuilt.
- 14:05 `feat` `xetal doc --json` (doc lane step 1, D72): the cross-reference model of a program or library, every item of it, of the libraries and macro libraries it imports and of System.xtlm when it calls one: written name, kind, public or private, inferred type, line, `###` section, `##` doc comment and `## >>` examples (S9), source, and the items it uses resolved to their file; new component `components/doc`.
- 13:56 `docs` The system macros released (macros lane step 18): docs/literate/macros.org covers every system macro (`f_ormat<`, `d_bg<`, `a_ssert<`, `p_anic<`, the compiler's `l_ine<`, `f_ile<`, `i_nclude<`, `c_fg<`, `e_rror<`), `demos/macros.xtl` shows `f_ormat<`, `a_ssert<` and `c_fg<`, the README lists them; demo goldens rebased on purpose.
- 13:37 `fix` Lean kernels (Saga 30 step 3, D56): `e_ach`, `m_ap`, `t_able`, `i_nner`, reduce and scan with a function of your own as one hand-written state machine each, nothing allocated per element (a lambda operand of `t_able` 11.6 to 7.2 allocations per call), every call in the same order; doc comments decided (S9: `##` documentation, `###` sections, `## >>` examples) and Saga 32 gains doctests.
- 13:32 `feat` `@ p_anic< "message {expr}"` (macros lane step 17): stops the program with `error[panic]` and the formatted message at the call, typed wherever it stands, on the new built-in `[]P_ANIC : Char -> a` (MC29, D57).
- 13:09 `feat` `@ f_ormat< "x = {x}"` (macros lane step 16, Rust's `format!`): `{expr}` holes of any expression, `{{` and `}}` braces, bad holes fail before the run, errors in a hole located in the string (MC28, D69).
- 12:34 `feat` `"cond" a_ssert< "message"` (macros lane step 15; System.xtlm now documented with `##` doc comments and `###` sections, its examples checked): a failed condition is reported on standard error as written, with the message and `[file:line]`, and the program goes on; `@` for no message (MC27, D68).
- 11:31 `feat` `@ d_bg< "expr"` (macros lane step 14, Rust's `dbg!`): the value of expr, after writing `[file:line] expr = value` to standard error; System.xtlm's comments now one block per macro (what it does, an example) for `xetal doc` (MC26, D67).
- 10:30 `feat` The compiler-only system macros (macros lane steps 9-13): `@ l_ine< @`, `@ f_ile< @`, `@ i_nclude< "path"` (a file's text as a string, Rust's `include_str!`), `@ c_fg< "name"` (the platform or a flag set with the new `xetal --cfg NAME`) and `"code" e_rror< "message"` (Rust's `compile_error!`), written in System.xtlm over the hooks `[]L_INE`, `[]F_ILE`, `[]I_NCLUDE`, `[]C_FG`; `u_se<` stays built in, with a comment in System.xtlm showing why (MC21 decided); MC25 proposed (include paths), D66.
- 10:24 `build` Merged PR #47 (macros lane step 8: the system macros written in X_eTaL in lib/System.xtlm, the hooks []R_EJECT and []S_TATEMENT, @ for an unused side); pages/ rebuilt.

## 2026-10-03

- 21:50 `feat` System macros written in X_eTaL (macros lane step 8): `lib/System.xtlm`, built in and loaded before every file, defines `i_f<`, `u_nless<` and `e_ach<` under `s:` (MC18, MC19); the Rust generators are gone; hooks `[]R_EJECT` and `[]S_TATEMENT` (MC20); `@` for a side with no argument, checked against the macro's parameter types (MC22); a macro library may not define a system macro, so the example's `m:u_nless<` is now `m:w_hen<`; `s:` stays an ordinary alias outside System.xtlm. Every expansion and spec result unchanged (two call-shape messages now mention `@`). Decisions MC18-MC20, MC22, MC24 recorded, MC21 proposed; D65.
- 21:35 `design` Decode on any numbers (B18, ask X9): `d_ecode` becomes `Num a => a -> a -> a` (Horner's rule; Int programs unchanged), `e_ncode` stays Int-only; planned as one small step before X_eTaL-libraries' Polynomials library; the asks ledger and status table regenerated (X9 planned; B18 planned).
- 21:26 `build` Merged PRs #43, #44 and #45 in order (macros lane steps 2-7: .xtlm macro libraries, xetal expand, the macros demo and literate document, long namespace prefixes); pages/ rebuilt.
- 21:20 `feat` Long namespace prefixes (MC13, macros lane step 7): an alias is a lowercase letter then lowercase letters or digits (`"combinators:" u_se< "Combinators"`, `"b2:" u_se< "Stats"`), the lexer and the alias check agreeing; `Abc:` and `2b:` rejected, a hidden (uppercase) namespace written in a file is `hidden-namespace`; `b2:` drawn as written, `combinators:` raised; xetal-mode colors them (D64). The proposed rule for running a macro renumbered MC23 (the user's System.xtlm decisions take MC18-MC22).
- 20:15 `demo` Macros, shown (macros lane steps 5-6): `demos/macros.xtl` (the system macros and the example macro library `Macros`, also in the live demo's Open menu) and the literate document `docs/literate/macros.org` (source that writes source: `i_f<`, `u_nless<`, `e_ach<`, `xetal expand`, macro libraries of your own, the mistakes caught), with goldens of the demo's run and its expansion.
- 18:36 `fix` Higher-order built-ins call a first-order built-in operand at once (Saga 30 step 2, D55): `t_able`, `i_nner`, `e_ach` and reduce with `'*`, `'+` and the like no longer go through the machine per call; bench/inner.xtl 8.3 s to 0.86 s, bench/table-right.xtl 0.63 s to 0.39 s; the cost guard's bounds lowered to match.
- 18:30 `feat` Macro libraries of your own (macros lane steps 2-4): `"x:" u_se< "Name"` finds `Name.xtl` and `Name.xtlm` together (MC11, components/lookup); a `.xtlm` defines `m:n_ame< := { left right -> ... }` (MC10, misdefinitions rejected); `"l" x:n_ame< "r"` runs the macro when the program is expanded and its text replaces the call, as statements or parenthesized by where it stands (MC12), expanded again to the depth limit; `xetal expand` and `xetal type X.xtlm` show them; the standard example `lib/Macros.xtlm` (`u_nless<`, `d_ef<`, `c_heck<`). MC23 proposed (first numbered MC18), D62, D63; the not-found golden rebased on purpose (it names both files).
- 17:21 `build` Merged PR #41 (macros lane step 1: system macros `i_f<`, `u_nless<`, `e_ach<` and `xetal expand`) and PR #42 (launch-docs lane step 3: the beginner path; the lane archived); pages/ rebuilt (the beginner page, the macros in the live demo) and docs/status.md regenerated.
- 16:20 `docs` The beginner path: `docs/literate/beginner.org`, X_eTaL in fifteen minutes (typing ASCII and seeing it drawn, arrays, functions and operands, an axis, a train, a library import, where to go next), every block run by the literate check; linked from the README (Quick Start and the documents), the live demo's Help and the literate index (which also gains trains.org).
- 15:40 `docs` The asks ledger: `docs/asks.md`, every ask the five sibling repositories filed (44) with its state here (12 landed, 4 partly, 24 planned, 3 declined, 1 new), each repro run against this build; generated by `scripts/asks.py` from `docs/asks.toml` (`just asks`), checked by the gate (decision D71).
- 15:38 `docs` Merged PR #40 (launch-docs lane step 2, the asks ledger).
- 15:20 `feat` System macros (macros lane step 1): `"c" i_f< "a; b"`, `"c" u_nless< "b"` (run-time guards) and `"w1 w2" e_ach< "template"` (a statement per word, `$w` replaced), built into the macro phase beside `u_se<`; `xetal expand` shows the program after expansion, spec cases pin it with `== EXPAND`, and errors in a macro's argument are reported inside the string (components/expand; MC14-MC17 proposed, D60, D61).
- 14:28 `docs` Merged PR #39 (launch-docs lane step 1, the status table); docs/status.md regenerated for the bound-condition and `#!` spec cases added on main since it branched.
- 14:27 `fix` A file starting with `#!` is a program, never a library (S5, D54): `xetal run` on a script that defines `l:` names reports `library-name-in-program` instead of treating it as a library (X_eTaL-games' ask).
- 14:27 `fix` A top-level condition stays a condition (T5, D53): `a := 1 2 > 0` binds `a : Bool`, so `1 * a`, `f_loat a` and `'+ r_/ a` work as they do on the unbound expression, and `a` prints as Bool; a bound condition used as a Float is a type mismatch.
- 14:10 `docs` The status table: `docs/status.md`, what works today (every built-in, language decision and standard library as works, partial or planned, with the spec cases and reference examples behind it), generated by `scripts/status.py` (`just status`), checked by the gate; the README's Status points at it (decision D70).
- 13:53 `plan` Launch reprioritized from docs/research4.txt: speed regression and gates, the promotion-blocker bugs (empty Char kind and library-call errors moved up), the terminal close-out, a front door landing page, a beginner path, status, docs, the asks audit and a tagged release; macros in a parallel lane; X_eTaL-demos/-games asks (bugs next, features after launch) and Saga 31 complex numbers planned.
- 13:53 `fix` `xetal --draw DIR run FILE` works as `xetal run --draw DIR FILE` does (ask E6 from X_eTaL-extensions): options may come before or after a subcommand; a bare script with a subcommand is a usage error; the usage line shows both forms.
- 13:53 `test` The higher-order cost guard (Saga 30 step 1): transitions and heap allocations per operand call of `t_able`, `e_ach`, reduce and `i_nner`, bounded at their measured costs (a primitive `t_able` makes 6.5 allocations per multiply); the demos' repro programs in `bench/`.
- 12:00 `plan` X_eTaL-extensions' asks E3-E6 planned: E6 (the `--draw` ordering bug) next after the speed guard, E4 (a clock: `[]TS`, `[]D_L`) beside the X4 quads step, E3 (the CLI as a library) after errors, E5 (library errors name the calling line) in Saga 27.
- 11:59 `feat` Typed screen control (QD6, Saga 25 step 7): built-in enums Color and Key named in a Terminal library (`t:RED`, `t:UP`), typed text builders (`[]F_G`, `[]B_G`, `[]B_OLD`, `[]A_T`, `[]C_LS`), `[]K_EY` (one key, raw at the CLI, waited for in the browser), `[]K_CHAR`, `[]E_RR`, `[]T_E`; the live demo draws placed and colored output as a grid.
- 09:23 `plan` Saga 30, the higher-order speed regression X_eTaL-demos found (t_able 2.7x, i_nner 1.5x slower since step 037): a deterministic guard, primitive operands run directly, lean kernels, release; steps 043-046, right after screen control.
- 09:18 `docs` docs/tuples.md: tuples in X_eTaL (missing), what first-class tuples would take layer by layer, and how other languages support them.
- 09:12 `plan` Saga 29, algebraic data (tuples, records, enums, matching), before errors; QD6 settled: screen control typed with built-in enums Color and Key (named in a Terminal library), pure text builders, never strings.
- 09:04 `plan` Saga 28, learn X_eTaL: a self-paced course in the REPL and a browser REPL (the terminal's session), right after Saga 25; the APL teaching workspaces (Saga 11) are translated to teach X_eTaL in its lesson format.
- 09:04 `feat` The live demo's terminal (Saga 25 step 6): programs run in the worker a slice at a time (Stop always works), and a program reading a line waits for it in the output pane, typed with a cursor and history, Enter to send, Ctrl-C to stop; no browser dialogs.
- 09:04 `docs` docs/combinators-macros-and-trains.md: combinators as library functions, trains and (planned) macros, ELI5, pros, cons, what each cannot do and why, and a table of every bird by form.
- 08:20 `plan` The user's idea, a Combinators.xtlm macro library (`c:Y_<` ties the knot at compile time: named recursion, no lazy parameter; `c:B_<` inlines), with the fibonacci demo's fifth way: step 051 in Saga 19.
- 08:17 `demo` Fibonacci a fourth way: recursion without a name, through the Combinators library's Y combinator (`c:Y_`, a lazy self parameter); the run golden rebased on purpose (one new line).
- 08:12 `plan` Saga 27, readable type errors (located, explained, hints, a literate type-errors document), asked for by the user, before the release cleanup (steps 053-057).
- 08:12 `feat` The terminal's grid and line editor (D51, Saga 25 step 5): components/console with xetal-screen (styled cells, wrapping, scrollback) and xetal-lineedit (browser keys translated, a line editor with history), plain Rust after web-sw-tos.
- 07:06 `plan` Saga 26, are we X_eTaL yet? (cleanup for a release, from docs/research3.txt): a generated status table, the plan audited, the docs synchronized, the ecosystem section, the asks ledger, a fresh-user walkthrough and the release candidate, after Sagas 25 and 19 and before web-release (steps 053-059).
- 07:06 `fix` The just-list golden rebased on purpose for the new `just bench` recipe (PR #38); it had been failing on main since that merge.
- 06:54 `feat` A run can wait for typed lines (D50, Saga 25 step 4): with an input queue, `[]R_EAD` takes the next line or stops the run as Waiting, and a fed line resumes it at that very call; the CLI still reads standard input.

## 2026-10-02

- 20:40 `build` Benchmarks: `bench/*.xtl` and `just bench` (best of three wall times, as a table), with the baseline and a profile of where the time goes in docs/speed.md.
- 19:57 `chore` Merge PR #37 (transpose lane released: Saga 24 done and archived).
- 19:45 `release` Transpose lane closed (Saga 24): retrospective in plan.md, the lane's saga archived.
- 19:26 `chore` Merge PR #36.
- 19:26 `refactor` The evaluator is steppable (D50, Saga 25 step 2): Core runs on an explicit machine whose state is data (components/step: xetal-step, xetal-prim), in slices of any size, the same output as one run; every spec case and golden unchanged.
- 19:26 `plan` Saga 19 (macros) moved right after Saga 25, before web-release (the user's order).
- 19:05 `refactor` Transpose retrofit: Mastermind's 1296 codes as `o_\ 1 + 6 6 6 6 e_ncode o_ffsets 1296` (was place values by `d_iv` and `m_od`), Hanoi's moves as rows by `o_\` (was two tables), TTTML's position code by `3 d_ecode o_\` (was an inner product with powers of 3). Outputs unchanged.
- 18:45 `docs` README: a section linking the X_eTaL repositories (demos, games, libraries, extensions), each with a short description and the live catalogs.
- 18:01 `chore` Merge PR #35.
- 17:31 `design` The terminal's evaluator is steppable, as web-sw-tos steps its emulator (D50, decided with the user): state as data, run in slices, waiting at `[]R_EAD` until a line is typed; two steps added to Saga 25 for it.
- 17:00 `plan` Saga 25 rewritten on the web-sw-tos model: a CLI emulated in the live demo with Rust, Yew and WASM (a cell grid, keys from the window, the program stepped by the page and resumed when a line is typed); the WASI build of the CLI is dropped (step cli-terminal-feature abandoned).
- 16:55 `docs` Transpose in the tour (demo and literate), README, idioms (beside APL's transpose) and the syntax poster's Axes panel; run-tour and run-echo-tour goldens rebased on purpose (only the new lines). `scripts/poster.py` trims its capture with Pillow where ImageMagick 7 is missing.
- 16:21 `chore` Merge PR #34.
- 16:11 `plan` X_eTaL-games' terminal request: step cli-terminal-feature next (a default-on `terminal` feature so `xetal-cli` builds for wasm32-wasip1), Saga 25 the terminal right after Saga 10 (a sw-tos-style browser terminal replacing `window.prompt`, input by `Atomics.wait` in the worker, named screen-control quads, decision QD6).
- 16:08 `feat` Float literals with an exponent (S8, ask D4 from X_eTaL-demos): `1.5e-7`, `6.02e23`, `2E3`; this also mends the formatter's round trip for very small and very large Floats, which it already wrote as `1e-7`.
- 15:20 `feat` Transpose under a subscript: `o_\_jk A` swaps axes j and k; one digit or three are an error, as is a repeated digit (decision B17).
- 15:05 `docs` The logo's tagline is fixed (eXperimental Extensible Typed Array Language, not eXtensible): new images/modern-xetal-logo.jpg from the user; the name picture and the pages rebuilt with it.
- 15:05 `chore` PRs #32 and #33, rebased by the lane after they were merged, recorded as merged (their content was already in main).
- 14:08 `chore` Merge PR #33.
- 14:08 `chore` Merge PR #32.
- 13:58 `fix` Type-checking a long strand of Int literals is linear (ask D1 from X_eTaL-demos): 8000 Ints took 2.1 s and now well under 0.01 s, and 20000 no longer overflow a normal thread's stack.
- 13:25 `feat` Transpose: `o_\ A` reverses the order of the axes (APL's monadic transpose) and `p t_ranspose A` permutes them (axis i of A becomes axis p[i]; a repeated or missing axis is an error), in a new crate `xetal-transpose` (decision B17).
- 13:10 `docs` ADVANCEDEX shows its APL glyphs on GitHub: the transcriptions use the characters themselves, since HTML character references are not decoded in code blocks. The gate's ASCII check covers README.md only while the docs rule is settled with the user.
- 13:10 `release` Trains lane closed (M7): retrospective in plan.md, M7 marked done in the PRD, the lane's saga archived.
- 12:48 `plan` The sibling repos' asks audited (each repro run against today's build): two steps inserted next in Saga 10 (int-strand-speed, ask D1; exponent-literals, ask D4, decision S8), Saga 22 speed (D2), Saga 23 host bindings and native packages (D3, E1), Saga 24 transpose (D9), and a trace step in Saga 17 (D8).
- 12:47 `docs` ADVANCEDEX transcribed: the 32 functions of the APL\\360 User's Manual's Appendix B (both editions, from the scans), each with its printed example, and the inventory filled in with the features X_eTaL needs for them (docs/apl/advancedex.md).
- 12:37 `plan` From X_eTaL-libraries' asks: Saga 20, array kinds (empty arrays remember Char, number or box; decision T9; fixes `d_isplay ""` drawn as numbers, ask X5), next after Saga 10; Saga 21, errors of one's own (assert, raise, catch; ask X3), after macros.
- 12:23 `chore` Merge PR #31 (trains retrofit).
- 12:23 `feat` Web: Open is a menu of collapsible groups (Demos, Classics, Libraries, Misc, Your files), each header a caret, its name and a count, all closed at first; arrows, Enter and Escape work, and a click outside closes it.
- 11:17 `docs` The name spelled out is the eXperimental Extensible Typed Array Language (one capital X: the e of XeTaL is Extensible's), fixed in the README, PRD, name and why documents, CLAUDE.md, the logo SVG and the Emacs mode.
- 10:35 `refactor` Trains retrofit: the Stats library's mean, deviations, variance and range written as trains (same results and types); factorial and Pascal's `u:f_act`, and the `e_ach` operands in word frequency, Pascal, magic squares and the reference, as trains. Outputs unchanged.
- 10:19 `plan` Saga 19, macros, after quads: `.xtlm` macro libraries exporting `m:name<` macros, `u_se<` finding `Name.xtl` and `Name.xtlm` in one directory, macro calls in statements and expressions, namespace prefixes of any length (decisions MC10 to MC13, from X_eTaL-libraries asks X1 and X2).
- 10:19 `chore` Merge PR #30 (trains docs).
- 10:06 `docs` Syntax poster: the Trains panel is nine cards (atop, dyadic atop, fork, dyadic fork, hook, self, tacks, longer trains, quoted or named), each with its rule as equivalent code and an example whose value `scripts/poster.py` checks against the spelled-out form; the capture is trimmed to the poster's height. The tour's train comments give the equivalent code (run-echo-tour golden rebased on purpose: only those comments changed).
- 08:41 `docs` Trains docs: the hook explained by what it computes.
- 08:40 `docs` Poster: the hook's note shows its effect, like the other trains.
- 08:38 `docs` Poster: captured with JuliaMono; the image shows the Trains panel.
- 07:41 `chore` Trains lane step 4 (docs) completed.
- 07:41 `docs` Trains documented in the tour, README, reference, a literate document beside the birds (docs/literate/trains.org) and the syntax poster.
- 07:10 `chore` Merge PR #29 (retrofit survey).
- 07:09 `chore` Merge PR #28 (trains diagnostics).
- 07:01 `docs` Dogfooding: the retrofit audit (pre-fills Saga 13a step 1).
- 06:24 `chore` Merge PR #38.
- 06:07 `chore` Trains lane step 3 (diagnostics) completed.
- 06:07 `feat` Errors in a train explain what the train means there.
- 06:04 `refactor` The higher-order built-ins are kernels (D50, Saga 25 step 3): each call of an operand is a step of the machine, so a run stops inside `e_ach`, reduce, `p_ower` and the rest; `xetal-kernel` combinators keep every call's order; the `Caller` callback is gone.
- 05:53 `plan` The user's requests: the demo menu, quads next, a retrofit saga.
- 05:45 `chore` Merge PR #27 (trains errors).

## 2026-10-01

- 21:21 `chore` Trains lane step 2 completed.
- 21:21 `feat` An error inside a train points at the element at fault.
- 21:06 `design` The trains entry is D45 (display took D44 first).
- 21:05 `chore` Merge PR #26 (trains fork law).
- 20:57 `chore` Saga step tour-update completed.
- 20:57 `docs` The tour shows the recent features: `c_at_2`, `r_eplicate`, `e_ncode`/`d_ecode`, trigonometry, Unicode strings, nested arrays (strands, `d_isclose`, `p_artition`, `m_ap`, `d_isplay`), pictures, `userlibs/` (demos/tour.xtl, docs/literate/tour.org).
- 20:41 `chore` Saga step footer-compact completed.
- 20:41 `fix` Web: the footer fits on one line: the build shown once, as Build (host commit time).
- 20:10 `chore` Saga step syntax-poster completed.
- 20:10 `docs` The syntax poster: every sample drawn by xetal (`scripts/poster.py`), published at pages/poster/, linked from the live demo's footer and Help, captured for the README in place of the image with bugs.
- 20:01 `chore` Merged PR #24: a tiny APL in X_eTaL.
- 19:37 `chore` Merged PR #23: the ADVANCEDEX inventory skeleton.
- 19:26 `chore` Saga step display completed.
- 19:26 `feat` `d_isplay` (any value as APL2's DISPLAY draws it, as a character matrix), `xetal --box` and the live demo's Boxed; Notebook is now an action (runs the whole program as a notebook), beside Run and Step; docs/notebook.md.
- 17:09 `build` Pages rebuilt with PR #22.
- 17:07 `chore` Merged PR #22: word frequency, N-Queens, ragged Pascal rows.
- 16:40 `chore` Merged PR #21: `--ascii`, nested arrays in plain ASCII (D42 and D43 kept in order).
- 16:19 `chore` Saga step line-by-line completed.
- 16:19 `feat` Web: Notebook (each statement drawn above its output) and Step / Reset, running a program a statement at a time.
- 16:16 `build` Pages rebuilt with PRs #19 and #20.
- 16:15 `chore` Merged PR #20: magmas, rock-paper-scissors(-lizard-Spock).
- 16:15 `chore` Merged PR #19: `p_artition` and `m_ap`; LeetCode 1805 exactly.
- 15:41 `chore` Merged PR #17: nested arrays in the core (`Box a`, string strands, APL2 DISPLAY printing).
- 14:48 `fix` `just pages` ran to the end at last (the screenshot's cleanup ended it with status 143 before the stamp); pages rebuilt with the leetcode demo.
- 14:43 `chore` Merged the leetcode lane's first PR (#16): numbers in a string (LeetCode 1805, 1796, 2042).
- 14:27 `chore` Saga step pages-current completed.
- 14:27 `test` The gate fails when a demo, library or literate document changed and pages/ was not rebuilt (`scripts/check-pages.sh`).
- 14:18 `build` Pages: the duck literate document and the `c_at_2` duck.
- 14:15 `chore` Merged the classics lane, part 15 (PR #15): `c_at` along an axis, and duck.org (the workaround and the fix).
- 13:52 `chore` Saga step mobile-pwa completed.
- 13:52 `feat` Web: the live demo on a phone (toolbar wraps, panes stack) and as an installable app that works offline; a phone screenshot in the README.
- 13:50 `chore` Merged the classics lane, part 14 (PR #14): swimming ducks by rotate.
- 13:40 `plan` duck handed to the classics lane.
- 13:35 `chore` Saga step downstream-provenance completed.
- 13:35 `fix` A vendored build can report the vendored commit: `XETAL_BUILD_SHA` (and host, timestamp) override the git lookup.
- 13:29 `chore` Merged the classics lane, parts 10 to 13 (PRs #10 to #13): `r_eplicate`, `e_ncode` and `d_ecode`, truth tables, bases, Roman numerals, nested-array decisions.
- 12:40 `chore` Merged the classics lane, part 9 (PR #9): magic squares and Mastermind.
- 11:31 `chore` Saga step streaming-output completed.
- 11:31 `feat` Web: programs run in a worker; output streams line by line, Stop and a spinner while running; Open sorted alphabetically; TTTML trains in rounds (no deep recursion in the browser).
- 11:08 `chore` Merged the classics lane, part 8 (PR #8).
- 10:55 `chore` Classics lane step classics-data completed.
- 10:55 `demo` Classics: histogram, sorting, run-length encoding; docs/dogfooding.md.
- 10:37 `docs` A wish list of unplanned ideas, prioritized and sized.
- 10:35 `chore` Merged the classics lane, part 7 (PR #7).
- 10:29 `docs` README: the colored reading-syntax guide, corrected (and its SVG source).
- 10:11 `chore` Classics lane step classics-sequences completed.
- 10:11 `demo` Classics: sequences (Horner, differences, moving averages) and cellular automata.
- 10:03 `docs` Hanoi says how to read its output (from peg, to peg; the divisor table).
- 09:58 `chore` Merged the classics lane, part 6 (PR #6).
- 08:35 `chore` Classics lane step classics-graphs completed.
- 08:35 `demo` Classics: graphs by inner product (matrix product, closure, Warshall, shortest paths).
- 08:22 `build` Pages: literate documents re-exported with the Tower of Hanoi.
- 08:21 `docs` README: the updated reading-XeTaL-syntax guide.
- 08:21 `chore` Merged the classics lane, part 5 (PR #5).
- 07:31 `chore` Merged the classics lane, part 4 (PR #4).
- 07:30 `chore` Classics lane step classics-hanoi-ways completed.
- 07:30 `demo` Classics: the Tower of Hanoi three ways (recursion, combinators, every move at once).
- 07:18 `plan` Classics lane: classics-hanoi-ways inserted.
- 07:12 `chore` Classics lane step classics-recursion completed.
- 07:12 `demo` Classics: Tower of Hanoi (watched as frames) and quicksort.
- 07:08 `docs` CHANGES.md caught up.
- 06:53 `plan` Classics lane: classics-draw-web done on main (the draw-pane step).
- 06:46 `build` Pages: the live demo with the number classics (PR #3).

## 2026-09-30

- 20:14 `chore` Merged the classics lane, part 3 (PR #3), keeping both demo lists.
- 20:11 `plan` streaming-output inserted: the web UI must not buffer output.
- 20:05 `chore` Saga step draw-pane completed.
- 20:05 `feat` Web: the Draw pane; pictures (`[]S_HOW`) shown under the output; the drawing classics listed again.
- 20:05 `chore` Classics lane step classics-numbers completed.
- 20:05 `demo` Classics: the number programs (sieve, primes, GCD, Fibonacci, factorial, Collatz).
- 19:40 `docs` README: the reading-XeTaL-syntax guide.
- 19:29 `chore` Merged the classics lane, part 2 (PR #2).
- 19:08 `test` Classics: one store per test binary in xetal-repl's picture test; PR 2 handoff.
- 19:02 `plan` Classics lane plans the ADVANCEDEX (1968) recovery, ports and an eras Rosetta.
- 19:01 `plan` draw-pane inserted: hide the drawing demos, but fix.
- 19:01 `chore` Saga step classics-merged completed.
- 19:01 `fix` After PR #1: handoff checks, the user's decisions recorded, a store-test race fixed (tests take independent resources), mode check covers subfolders, web build output untracked.
- 18:58 `chore` Classics lane step classics-literate completed.
- 18:49 `docs` Literate: the classics walkthrough with pictures; `frames-to-webp`.
- 18:32 `feat` Literate: `ob-xetal` saves pictures with `:file`; a session shows each picture once.
- 18:27 `plan` Classics lane: literate next, the Draw pane after the program steps.
- 18:25 `plan` classics-merged follow-ups inserted.
- 18:24 `chore` Merged the classics lane, part 1 (PR #1).
- 18:10 `docs` Classics lane HANDOFF.md: what PR #1 covers and what to do locally.
- 18:04 `chore` Saga step latex-gallery completed.
- 18:04 `test` LaTeX: every shipped line checked by KaTeX, with a gallery page; printer fixes it found.
- 18:01 `chore` Classics lane step classics-draw-raster completed.
- 18:01 `feat` Draw: large grids as images; Mandelbrot still, zoom and fly-over.
- 17:37 `chore` Classics lane step classics-draw-path completed.
- 17:37 `feat` Draw: `[]P_ATH` and the Turtle library; turtle demo with Koch and Sierpinski.
- 17:37 `chore` Saga step userlibs completed.
- 17:37 `feat` Libraries of your own live in `userlibs/`, on the search path; running a library lists its exports.
- 17:26 `docs` Classics lane HANDOFF.md for the local agent; literate check fixed on Linux.
- 17:17 `design` userlibs: `./userlibs` on the library search path.
- 17:15 `chore` Saga step unicode-strings completed.
- 17:15 `design` Strings and comments may hold any Unicode (I1, ST2 revised).
- 17:13 `chore` Classics lane step classics-draw-grid completed.
- 17:13 `feat` Draw: `[]G_RID` and `[]S_HOW`, `--draw DIR`, `just draw`; Life animated.
- 16:59 `feat` Draw: `xetal-draw`, arrays as self-contained SVG grids with animated frames.
- 16:56 `chore` Classics lane step classics-trig completed.
- 16:56 `feat` Trigonometry: `s_in`, `c_os`, `a_tan` in radians, and the niladic `p_i`.
- 16:51 `chore` Classics lane step classics-broken-pipe completed.
- 16:51 `fix` CLI: a closed stdout ends the run quietly (SIGPIPE, exit 141).
- 16:51 `plan` unicode-strings inserted (Unicode allowed in strings).
- 16:49 `chore` Saga step name-image completed.
- 16:49 `docs` The name page shows the favicon and a picture of every spelling.
- 16:42 `chore` Classics lane step classics-index completed.
- 16:42 `demo` Classics: Pascal's triangle and the classics index.
- 16:32 `chore` Saga step literate-rendered-first completed.
- 16:32 `docs` Literate: the drawn form first in the `.org` files too.
- 16:28 `plan` Classics lane: graphics steps inserted after Pascal; decisions recorded.
- 16:19 `chore` Saga step names completed.
- 16:19 `docs` The name: how to say it (Ecks-e-tal) and every way it is spelled.
- 16:17 `plan` Classics lane started (the classic APL programs); decisions recorded.
- 16:04 `chore` Saga step hello-library completed.
- 16:04 `demo` Hello, a library of your own, with a demo and a literate document.
- 15:05 `plan` hello-library moved next.
- 15:04 `chore` Saga step bird-names completed.
- 15:04 `docs` Bird names capitalized (the Warbler, the Sage Bird); I is the Idiot Bird.
- 14:59 `docs` CHANGES.md: every commit summarized by day.
- 14:38 `plan` bird-names and names queued.
- 14:38 `chore` Saga step literate-decorated completed.
- 14:38 `feat` Literate web pages draw each block decorated (`xetal render --html`), the typed lines after it as comments.
- 14:31 `plan` hello-library queued after literate-decorated.
- 14:26 `plan` literate-decorated moved next.
- 14:24 `docs` XeTaL and the APL skeptic's bingo card.
- 14:09 `docs` "Why another language?": XeTaL fills in the Programming Language Checklist.
- 14:02 `chore` Saga step resizable-panes completed.
- 14:02 `feat` Web: draggable, saved pane split (no more squeezed ASCII pane); Run disabled for a library.
- 13:50 `plan` latex-gallery queued after resizable-panes.
- 13:47 `chore` Saga step latex-anchors completed.
- 13:47 `fix` LaTeX output: axis subscripts and exponents anchored so KaTeX/LaTeX accept them.
- 13:38 `plan` latex-anchors (bug) and literate-decorated inserted before resizable-panes.
- 13:36 `chore` Saga step literate-html completed.
- 13:36 `feat` Literate Org documents exported as web pages; new Life and Libraries documents; Literate link no longer 404s.
- 13:16 `plan` literate-html moved ahead of line-by-line.
- 13:15 `chore` Saga step browser-io completed.
- 13:15 `feat` Web: Open, Save, Save as in browser storage; user libraries; `[]R_EAD` via a prompt.
- 12:53 `docs` XeTaL's answers to ngn's array-language permission request.
- 12:47 `docs` README: prominent live-demo link under the logo.
- 12:46 `plan` browser-io scheduled before line-by-line.
- 12:45 `chore` Saga step pages completed.
- 12:45 `feat` Web: live demo published with Help dialog, footer, logo, favicon; pages built locally, deployed by workflow.
- 12:08 `plan` pages scheduled before line-by-line and display.
- 12:08 `chore` Saga step yew-app completed; line-by-line and display queued.
- 12:08 `feat` Web: the editor in the browser (Yew): ASCII, live rendered, types/output panes, Zoom; `just web`.
- 11:23 `chore` Saga step match completed.
- 11:23 `feat` `m_atch`: whole-array match, as APL's match.
- 10:58 `chore` Saga step wasm-core completed.
- 10:58 `feat` Web: engine builds for wasm32; files and libraries through a host-installed store.
- 10:34 `docs` README: opening statement below the logo.
- 10:12 `plan` Web-playground saga (M9) started, six steps.
- 10:09 `chore` Combinators saga (M6) archived.
- 10:09 `chore` Combinators saga completed.
- 10:09 `release` M6: tour page, fresh screenshots and video, plan reordered for the live demo.
- 09:37 `chore` Saga step raised-decimal completed.
- 09:37 `feat` Display: decimal exponents raised, with a middle dot as the point.
- 09:15 `chore` Saga step reference completed.
- 09:15 `docs` Built-in reference: every built-in, examples executed, axes shown three ways; generated and gate-checked.
- 09:05 `docs` README: modern logo centered above the title.
- 09:05 `demo` keys.xtl: explicit comments, typed keys on every line, more axis forms.
- 08:36 `chore` Saga step keys-demo completed.
- 08:36 `demo` keys.xtl: every input form drawn beside what you type.
- 08:29 `docs` README: logo centered above the title.
- 08:26 `chore` Saga step logo completed.
- 08:26 `docs` Logo: the decorated name typeset as SVG.
- 08:12 `chore` Saga step idioms completed; logo and keys-demo queued.
- 08:12 `docs` Idioms: XeTaL beside Java, JS, Python, C++, Rust and APL2, Dyalog, J, BQN; every entry runs.
- 07:00 `chore` Saga step notebook completed; idioms queued.
- 07:00 `docs` Combinators in the tour; literate birds.org; Life steps with function power.
- 06:35 `design` Style: no `$` suffix for text-producing functions.

## 2026-09-29

- 20:41 `chore` Saga step tttml-play completed.
- 20:41 `feat` System names (`[]N_PUT`, `[]N_GET`, `[]R_EAD`), `f_ormat`, `n_umbers`; TTTML trains, saves, loads and plays you.
- 20:13 `chore` Saga step combinator-diagrams completed.
- 20:13 `docs` Six annotated combinator diagrams for APL, J and BQN readers.
- 20:05 `chore` Saga step life-diagram completed.
- 20:05 `feat` `xetal diagram`: annotated SVG of the Life line, callouts checked against tokens; stale check in gate.
- 18:33 `chore` Saga step tttml-literate completed.
- 18:33 `feat` TTTML standard library and literate doc; notebooks stream in one pass, laid out as an APL session.
- 16:03 `chore` Saga step tttml completed; tttml-literate and tttml-play queued.
- 16:03 `demo` TTTML: a tic-tac-toe learner ported from sw-apl; never loses to a random player.
- 15:27 `plan` tttml inserted ahead of life-diagram (top priority, demo today).
- 15:24 `chore` Saga step editor-panes completed.
- 15:24 `feat` Editor: Ctrl-T zoom, strongly marked focused pane, visible cursor in both panes.
- 14:27 `docs` Recommend JuliaMono, with macOS install steps.
- 14:12 `docs` README font recommendations, glyph coverage checked.
- 13:58 `chore` Saga step maybe completed.
- 13:58 `feat` Maybe library (Church-encoded) and monads demo.
- 13:47 `chore` Saga step combinators-library completed.
- 13:47 `feat` Combinators library: 38 typed birds plus Y; demo; untyped birds demo.
- 13:24 `chore` Saga step power completed.
- 13:24 `feat` Function power `f_^n` and built-in `p_ower`; `just` recipes skip cargo when nothing changed.
- 11:37 `chore` Saga step untyped-notebook completed.
- 11:37 `feat` Notebook runs honor `--untyped`; every `just` recipe smoke-tested in the gate.
- 11:00 `chore` Saga step aviary completed.
- 11:00 `feat` Aviary doc; `xetal type` on a library; fix duplicate-definition across nested library imports.
- 09:53 `plan` System I/O noted: files in the quad namespace, `[]S_VO` reserved.
- 09:53 `plan` Combinators saga (M6) started.
- 09:39 `design` Quad functions take no `!`.
- 09:38 `design` System names (quads) decided; scheduled as Saga 12.
- 09:35 `chore` Libraries saga (M6b) archived.
- 09:35 `chore` Saga step libs-docs-release completed (saga done).
- 09:35 `docs` M6b libraries tour, docs sync, Saga 8 retrospective.
- 09:17 `plan` Saga 12: port the sw-apl workspaces as dogfooding.
- 09:02 `chore` Saga step tools completed.
- 09:02 `feat` REPL, notebooks, org sessions and the editor all load libraries.
- 08:18 `chore` Saga step org-babel completed.
- 08:18 `feat` Emacs xetal-mode, ob-xetal (Org Babel), literate tour; `xetal run --context`.
- 01:16 `plan` Saga 13: Yew/WASM live demo of the TUI.
- 01:09 `chore` Saga step readme-rewrite completed.
- 01:09 `docs` README as overview; milestone tours in docs/; reproducible images and video; `run --echo --delay`.
- 00:39 `chore` Saga step first-library completed.
- 00:39 `feat` First standard library (Stats); run, eval and type expand imports; case-insensitive-disk lookup fixed.
- 00:27 `chore` Saga step namespaces completed.
- 00:27 `feat` Macro: namespaces across files (hidden namespaces, exports, privates).
- 00:13 `chore` Saga step imports completed.
- 00:13 `feat` Macro: find, validate, resolve and load imports, with cycle detection.
- 00:08 `chore` Saga step sources completed.
- 00:08 `feat` Macro: multi-file source map (xetal-sources).
- 00:04 `plan` Libraries saga (M6b) started.

## 2026-09-28

- 23:56 `chore` TUI saga (M5b) archived.
- 23:56 `chore` Saga step tui-docs-release completed (saga done).
- 23:56 `docs` M5b tour, debugger design notes, Saga 7 retrospective.
- 23:53 `chore` Saga step repl-live completed.
- 23:53 `feat` REPL line drawn decorated as you type, with history.
- 23:46 `chore` Saga step array-view completed.
- 23:46 `feat` Values laid out as grids; editor shows results as grids.
- 23:39 `chore` Saga step macro-color completed.
- 23:39 `feat` View: macros in bold yellow.
- 23:36 `design` Function power spelling decided; libraries saga moved before combinators.
- 23:28 `chore` Saga step demo-fixes completed.
- 23:28 `demo` Life iterates, tour shows every axis form, `just install`, tour made executable.
- 23:04 `chore` Saga step comment-rendering completed.
- 23:04 `feat` View: comments keep their column; backquoted code in comments drawn decorated.
- 22:52 `chore` Saga step diamond-glyph completed.
- 22:52 `feat` Render: `;` as a black diamond.
- 22:48 `chore` Saga step just-args completed.
- 22:48 `fix` `just run`/`eval` pass flags through; tour rolls real dice.
- 22:39 `chore` Saga step echo-run completed.
- 22:39 `feat` `xetal run --echo`: a file as a notebook; `just show`.
- 22:29 `chore` Saga step language-tour completed.
- 22:29 `demo` Commented language tour (demos/tour.xtl).
- 22:27 `chore` Saga step operand-colors completed.
- 22:27 `feat` View: symbols light blue; a quote takes its function's color.
- 22:20 `chore` Saga step alpha-omega-glyphs completed.
- 22:20 `feat` Render: lambda arguments as APL alpha and omega.
- 22:16 `chore` Saga step editor completed.
- 22:16 `feat` `xetal edit`: live render and types, pane focus and scrolling, Emacs keys; `just pp`.
- 21:58 `chore` Saga step tui-foundation completed.
- 21:58 `feat` TUI foundation: buffer, keymap, panes, terminal guard.
- 21:53 `chore` Saga step view-model completed.
- 21:53 `feat` Front-end-agnostic view model; `render --color`.
- 21:42 `chore` Saga step lambda-glyphs completed.
- 21:42 `feat` Render: lambda arguments as subscript r and l.
- 21:36 `plan` TUI saga (M5b) started, inserted before combinators.
- 19:24 `chore` Rotate-and-axes saga (M5) archived.
- 19:24 `chore` Saga step m5-docs-release completed (saga done).
- 19:24 `docs` M5 tour, Saga 6 retrospective.
- 19:13 `chore` Saga step rotate-demo completed.
- 19:13 `demo` Animated 2-D rotate; `just animate`.
- 19:09 `chore` Saga step rotate-properties completed.
- 19:09 `test` Property tests for rotate, reverse and axis subscripts.
- 16:19 `chore` Saga step justfile completed.
- 16:19 `build` justfile as the project's front door.
- 12:46 `plan` justfile step inserted.
- 12:46 `chore` Saga step life-runs completed.
- 12:46 `demo` Life one-liner runs: demo, golden, README output.
- 12:44 `chore` Saga step multi-axis completed.
- 12:44 `feat` Multi-axis rotate and reduce; Life acceptance passes through general rules only.
- 12:39 `chore` Saga step axis-subscripts completed.
- 12:39 `feat` Axis subscripts on any function.
- 12:27 `chore` Saga step rotate-reverse completed.
- 12:27 `feat` Rotate `o_-` and reverse `r_ev` on the leading axis.
- 12:23 `plan` Rotate-and-axes saga (M5) started.
- 12:21 `plan` Church-encoded monad example added to the combinators saga.
- 12:17 `chore` Higher-order saga (M4) archived.
- 12:17 `chore` Saga step m4-docs-release completed (saga done).
- 12:17 `docs` M4 tour, Saga 5 retrospective, status sync.
- 12:14 `chore` Saga step hof-properties completed.
- 12:14 `test` Property tests for the higher-order and search built-ins.
- 12:04 `chore` Saga step roll completed.
- 12:04 `feat` `r_oll!` with a test-only seed; REPL replays keep rolls stable.
- 11:56 `chore` Saga step search-builtins completed.
- 11:56 `feat` Search and order built-ins: `i_ndexOf`, `m_ember?`, `u_nique`, `s_ort`, `g_rade`, `w_here`.
- 10:23 `chore` Saga step inner-compose-swap completed.
- 10:23 `feat` `i_nner`, `c_ompose` and `s_wap`.
- 09:49 `chore` Saga step each-table completed.
- 09:49 `feat` `e_ach` (dyadic by currying) and `t_able`.
- 07:38 `chore` Saga step reduce-scan completed.
- 07:38 `feat` Reduce and scan: built-ins applying function values.

## 2026-09-27

- 23:55 `plan` Higher-order saga (M4) started.
- 23:45 `chore` Arrays saga (M3) archived.
- 23:45 `chore` Saga step m3-docs-release completed (saga done).
- 23:45 `docs` M3 tour, Saga 4 retrospective, status sync.
- 23:43 `chore` Saga step repl completed.
- 23:43 `feat` `xetal repl` with persistent definitions and types.
- 23:41 `chore` Saga step strings completed.
- 23:41 `feat` Char comparisons (Eq/Ord), string structure, Float printing.
- 23:35 `chore` Saga step life-docs completed.
- 23:35 `docs` Only the tested Life one-liner appears in docs, enforced by a golden.
- 23:31 `chore` Saga step concise-refactor completed.
- 23:30 `refactor` Built-in catalog codegen, facade `lib.rs`, reg-rs goldens replace CLI test code.
- 23:22 `chore` Saga step structural-builtins completed.
- 23:22 `feat` Structural built-ins (shape, reshape, take, drop, select, cat...); M3 demo.
- 23:12 `chore` Saga step identity-tacks completed.
- 23:12 `feat` `i_d`, `l_eft`, `r_ight`; S and Phi combinators pinned.
- 23:10 `chore` Saga step array-core completed.
- 23:10 `feat` Dense arrays, strands, strings, scalar extension.
- 23:02 `design` Identity and tacks as three built-ins; identity-tacks step inserted.
- 23:00 `chore` Saga step num-dictionaries completed.
- 23:00 `fix` Number-type dictionary passing closes the polymorphic-literal gap.
- 22:51 `chore` Saga step components-layout completed.
- 22:51 `refactor` Components layout of multi-crate workspaces; xetal-types split.
- 22:47 `plan` Types-and-unit archived; arrays saga (M3) started.
- 22:40 `chore` Saga step m2-docs-release completed (saga done).
- 22:40 `docs` M2 tour, Saga 3 retrospective, status sync.
- 22:39 `chore` Saga step type-cli completed.
- 22:39 `feat` `xetal type`; type-checked eval and run, `--untyped` to skip.
- 22:27 `chore` Saga step infer completed.
- 22:27 `feat` Algorithm W over Core with Haskell-style numeric typing.
- 22:20 `chore` Saga step type-core completed.
- 22:20 `feat` Types, unifier with occurs check, Num class, schemes.
- 22:17 `chore` Saga step nesting-limit completed.
- 22:17 `fix` Nesting limits: pathological input is an error, not a stack overflow.
- 22:13 `plan` Calculus saga archived; types-and-unit (M2) started.
- 22:11 `chore` Saga step m1-docs-release completed; calculus saga done.
- 22:11 `docs` M0/M1 tour, architecture synced, saga retrospective.
- 22:09 `chore` Saga step scalar-eval completed.
- 22:09 `feat` Strict scalar evaluator; `xetal eval`, `run`, `xetal FILE`; M1 demos.
- 21:58 `chore` Saga step core-desugar completed.
- 21:58 `feat` Core IR, desugaring from the surface AST, `xetal core`.
- 21:50 `chore` Saga step canonical-fmt completed.
- 21:50 `feat` Canonical formatter, `xetal fmt`.
- 21:45 `fix` Missing Cargo.lock entry for the parser's proptest dependency.
- 21:45 `chore` Saga step parser completed.
- 21:45 `feat` Parser, `xetal parse`, syntax and ambiguity corpus.
- 21:35 `chore` Saga step render-revision completed.
- 21:35 `feat` Render: full display rules; design.md and input.md rewritten.
- 21:27 `chore` Saga step lexer-revision completed.
- 21:27 `feat` Lexer revised to lang-choices; interim renderer.
- 21:13 `plan` Foundations archived; calculus saga started; plan, PRD, design synced.
- 21:07 `chore` Saga step lang-choices-2 completed.
- 21:07 `design` lang-choices review complete (R6: lexical resolution, shadowing warns).
- 21:05 `design` R5: Int ^ Int is Int; negative exponent errors.
- 21:05 `design` R4: function first, then arguments right to left.
- 21:04 `design` R3: `l:` is the export list; `u:x` is an error.
- 21:02 `design` R2: `x!=3` is an error; complex numbers queued.
- 20:59 `design` R1: multi-axis reduce and scan.
- 20:53 `design` Q50: annotations reserved; consistency fixes.
- 20:50 `design` Q49: arithmetic, search and effect built-ins; `d_iv`/`m_od` order.
- 20:47 `design` Q48: exact `=`, tolerant `e_q~`.
- 20:46 `design` Q47: true division; divide by zero errors.
- 20:37 `design` Q46: APL2/BQN-style nested arrays, after Life.
- 20:35 `design` Q45: axis subscripts on any function.
- 20:33 `design` Q44: quote lambda literals and trains.
- 20:30 `design` Q43: strict by default, `~` lazy parameters.
- 20:21 `design` Q42: printed result format.
- 20:19 `design` Q41: dfn-style guards with spaced `?`.
- 20:18 `design` Q40: trains in `[ ]`, forks, atop.
- 20:15 `design` Q39: higher-order built-in names.
- 20:13 `design` Q38: chained operands, nearest first.
- 20:11 `design` Q37: a quoted operand binds to the function on its right.
- 20:09 `design` `o_ffsets` (0-origin) beside 1-origin `r_ange`.
- 20:07 `design` Q36: structural built-in names.
- 20:04 `design` Q35: index origin 1.
- 20:03 `design` Q34: built-in naming, words with APL-meaning marks.
- 19:59 `design` Q33: command `xetal`, alias `x_etal`.
- 19:57 `design` 32d: macro-phase error list.
- 19:29 `design` 32c: explicit alias, `l:` for libraries, per-file scoping.
- 19:24 `design` Q32: macro phase and the `u_se<` library macro.
- 19:08 `design` Q30-Q31: string literals; strings as Char vectors.
- 19:03 `design` Q29: a symbol applied to one argument is an error.
- 19:00 `chore` Saga step lang-choices completed.
- 19:00 `docs` Language decisions recorded in docs/lang-choices.md.
- 16:00 `chore` Saga step syntax-proposal completed.
- 16:00 `docs` Syntax proposal after re-reading the research.
- 15:48 `chore` Saga step decorated-render completed.
- 15:48 `feat` Lossless raw/decorated Unicode render, LaTeX output, input guide.
- 15:29 `chore` Saga step lexer-tokens completed.
- 15:29 `feat` Full v0 lexer with spans, rejection corpus, `xetal lex`.
- 15:08 `chore` Saga step life-rule-and-checklist completed.
- 15:08 `fix` Life one-liner corrected to Conway's rule; sw-checklist conformance.
- 14:23 `docs` Life rule pinned against the sw-apl reference.
- 13:29 `chore` Saga step workspace-scaffold completed.
- 13:29 `feat` Scaffold: Cargo workspace, spec-case harness, reg-rs, gate.
- 13:10 `plan` Bootstrap planning docs (PRD, design, architecture, plan) and first saga.
- 12:25 `chore` Initial commit.
