# Speed

How fast X_eTaL runs, measured with the benchmarks in `bench/` and three
demos. `just bench` (or `scripts/bench.sh [RUNS]`) builds the release
binary, runs each program three times and prints the best wall time as
a table. Timings depend on the machine, so compare runs made on one
machine; the benchmarks are not part of the gate.

## The benchmarks

| Program | What it times |
| ------- | ------------- |
| `bench/int-add.xtl` | three elementwise operations on 1M Ints |
| `bench/float-mul.xtl` | three elementwise operations on 1M Floats |
| `bench/reduce.xtl` | five reductions with a primitive operand, 1M Ints each |
| `bench/scan.xtl` | a scan with a primitive operand, 1M Ints |
| `bench/rotate.xtl` | three rotations of a 1000 by 1000 matrix |
| `bench/table.xtl` | an outer product of 1000 by 1000, reduced |
| `bench/life.xtl` | Conway's Life on a 200 by 200 torus, 20 generations |
| `bench/each.xtl` | each with a lambda on 300K Ints |
| `bench/table-lambda.xtl` | an outer product with a lambda, 600 by 600, reduced |
| `bench/table-right.xtl` | spreading with `t_able` and `'r_ight`, 512 by 512, four times |
| `bench/inner.xtl` | a matrix product with `i_nner`, 64 by 512 by 64, four times |
| `bench/matmul.xtl` | a small matrix product, 16 by 16, 300 times through `p_ower` |
| `bench/transpose.xtl` | five transposes of a 1500 by 1500 matrix |
| `bench/rosetta-update.xtl` | the Rosetta stone's update phase: 3000 ticks through `Comparison` |
| `bench/rosetta-scene.xtl` | the stone's scene phase: 300 frames of geometry, both halves turned and ordered |
| `bench/rosetta-svg.xtl` | the stone's SVG phase: 100 frames of the twelve panels as markup through `Svg` |
| `demos/classics/mandelbrot.xtl` | the Mandelbrot zoom (Float planes, many steps) |
| `demos/classics/mastermind.xtl` | Mastermind's scoring against all 1296 codes |
| `demos/tttml-train.xtl` | TTTML learning tic-tac-toe by playing itself |

Each benchmark program prints one small value (a count, a sum, a
shape), so printing does not count.

## Regression check

`just bench-check` times every program in `bench/` (the release
build, best of 5) and compares it with this machine's baseline,
`bench/baseline/HOST.tsv` (HOST is `hostname -s`). A program more than
15% slower than its baseline, and slower by more than 15 ms, fails
the check; it prints each program's baseline, time now and change.
`just bench-bless` records the times now as the baseline: run it on a
quiet machine (other builds running make the times swing by a third),
and blessing a slowdown needs the user's approval, said in the commit
message. `BENCH_LIMIT` and `BENCH_FLOOR` change the percentage and the
floor. The check is part of the release checklist; the gate keeps the
deterministic guard instead (`components/step/crates/xetal-step/tests/cost.rs`:
transitions and allocations per operand call, which do not depend on
the machine).

## Baseline

Release build, best of 3, in the cloud sandbox (2 cores, Intel Xeon
at 2.80 GHz), on 2026-10-02:

| Program | Best of 3 (s) |
| ------- | ------------- |
| `bench/float-mul.xtl` | 0.252 |
| `bench/int-add.xtl` | 0.198 |
| `bench/life.xtl` | 1.658 |
| `bench/reduce.xtl` | 1.628 |
| `bench/rotate.xtl` | 0.194 |
| `bench/scan.xtl` | 0.463 |
| `bench/table.xtl` | 0.299 |
| `demos/classics/mandelbrot.xtl` | 7.665 |
| `demos/classics/mastermind.xtl` | 0.786 |
| `demos/tttml-train.xtl` | 14.122 |

## The Rosetta stone's frame

The stone (`demos/rosetta/`, docs/rosetta.md) draws a frame per tick:
`update` (the state machine), `scene` (the geometry) and the SVG text
of twelve panels. Its budget is 30 frames a second, 33 ms, in the
browser's worker. Measured with the release build in the cloud
sandbox (2 cores) on 2026-10-06, the three phases from the benchmarks
above and the whole frame from the program itself under 300 scripted
ticks (`xetal run --events`):

| Phase | Per frame, before | Per frame, after |
| ----- | ----------------- | ---------------- |
| update (`cm:t_ick`) | 0.2 ms | 0.2 ms |
| scene (`st:r_ing` twice, `st:p_ainting`) | 0.5 ms | 0.5 ms |
| SVG text (twelve `st:p_anel`) | 34 ms | 9 ms |
| the whole frame, from the program | 37 ms | 16 ms |

The cost was all in `Svg`: `v:e_scape` ran a lambda over every
character of every attribute value and text (about 8 us a character
through the machine, 180 us for one font-family value) and joined the
pieces with a boxed reduce, and a frame escapes some hundreds of
texts. "After" is one change in X_eTaL, not Rust: text with none of
`&<>"` (found with one primitive `m_ember?`) is returned as it is, and
only text with a special character takes the slow path. The frame
meets its budget on the CLI with headroom of two; the worker's share
in the browser is for the page's own measurement (the browser's
performance panel, recording a few seconds of the stone turning), as
wasm32 is not built in this sandbox. What is left (about 6 ms of the
16 is the faces: `[]V_IEW`, the guessed classes, the escapes that do
have specials, `j_oin`) is the Saga 30 case: a lambda operand costs
about 8 us a call, and a reduce with a lambda over boxed texts is
quadratic in copies. Nothing moved into Rust.

## Where the time goes

Profiled with `perf record -g` on the release build:

- **Reduce and scan** (`bench/reduce.xtl`): about 330 ns per item. The
  operand is applied through the evaluator's `Caller` once per pair
  (`Caller::call` and `prim` lead the profile), with an allocation and
  a free for each intermediate value.
- **Elementwise arithmetic** (`bench/int-add.xtl`): `xetal_prim::call::
  scalar2` runs once per item on `Value` enums, collected through
  iterator adapters into a new vector; about 30 to 60 ns per item per
  operation.
- **Copies of whole arrays**: `Vec::clone` leads the Life and TTTML
  profiles (19.6% and 15.1%): arrays are copied where they could be
  shared or moved (`a_mend` and `c_at` no longer copy an array nothing
  else holds; see below).
- **Axis moves**: `move_axis` (9.6% of Life) copies the array for
  every subscripted function.

## Arrays with one owner, changed in place

A value never changes, so `v a_mend (i, x)` and `s c_at x` give new
arrays and leave the old ones as they were. Until X_eTaL-data-structures'
DS3 and X_eTaL-algorithms' X1 (here AL1, D236), each also copied the
whole array, even when nothing else could see the old one, so n writes
or pushes cost O(n^2). The array is now changed in place when nothing
else holds it:

- `x! := x! a_mend (p, v)` and `x! := x! c_at y` change the
  variable's array where it lies (a `!` variable anywhere: a local, a
  top-level one, an `h:` global changed in a function).
- At a local's last use (a function's parameter or a name bound in its
  body, which no nested lambda or lazy argument mentions; found in Core
  before the run) the value moves out of the variable instead of being
  shared, so `u:f (s c_at k, k - 1)` hands `c_at` an array it alone
  holds. A built-in takes its arguments, not copies of them.
- Appends grow the storage geometrically, so n pushes are O(n).

Aliases, old versions, a pattern's other parts and a debugger's journal
all hold the array too, so then it is copied as before; while a
debugger keeps a journal nothing moves (it shows locals later). A
top-level variable never moves, so a session's later lines still see
it. A failed write leaves the variable as it was.

The repros, release build, best of 3 (this container):

| Program | Before | After |
| ------- | ------ | ----- |
| 32,000 pushes by `c_at` on a recursive parameter (DS3) | 9.4 s | 0.11 s |
| 32,000 writes by `a_mend` on a recursive parameter (A3) | 13.3 s | 0.08 s |
| 32,000 writes to an `h:w!` global from a function (A3) | 13.1 s | 0.08 s |
| 128,000 writes by `a_mend` on a recursive parameter | minutes | 0.3 s |

They are `bench/own-*.xtl`; `reg/own-repros` runs them at full size in
the gate with a time limit, and
`components/step/crates/xetal-step/tests/own.rs` keeps the
deterministic guard: the bytes a write or a push allocates stay the
same as the array grows (about 1.3 to 2 KB, the machine's frames; a copy
at 4000 items is over 100 KB), and random programs that write and push
from any earlier version print what a model of copying gives, with and
without a journal.

## Reading one item of a stored array

Until X_eTaL-data-structures' DS4 and X_eTaL-extensions' E11 (step
259), a built-in that read an array (`s_elect`, `f_irst`, `t_ake`
and most others) first copied every item of a stored one, so
`i s_elect v` cost the length of `v`: a loop that reads as it walks
(a heap's sift, a union-find path, a binary search, a replay) was
quadratic. Only a vector still held as a range read quickly. The
built-ins now share the array they read (xetal-value's `as_array` and
`as_vector` give the stored array itself); one that changes it takes
its own copy, so values are unchanged.

DS4's loop (20,000 reads of one item of a vector of 64,000, release
build, this container):

| The vector | Before | After |
| ---------- | ------ | ----- |
| `r_ange n` | 0.09 s | 0.07 s |
| `(r_ange n) a_mend (1, 5)`, read by `s_elect` | 5.41 s | 0.08 s |
| the same, read by `f_irst p` | | 0.07 s |
| `g_rade r_ange n` | 4.91 s | 0.08 s |
| `(1 + 7 * r_ange n) m_od n` | 6.45 s | 0.08 s |

E11's case, 3,000 selections from a vector of 100,001, takes 0.02 s.
`components/step/crates/xetal-step/tests/reads.rs` keeps the
deterministic guard: the bytes a read allocates (one item, the first,
or two by `s_elect`, of vectors made by `a_mend`, `g_rade` and `m_od`)
stay the same from 1,000 items to 16,000 (a copy at 16,000 was over
500 KB a read).

### Through a drop or a take

`n d_rop v` and `n t_ake v` of a stored vector give a window on it,
not a copy (step 265): the vector, a start and a count, which `f_irst`,
`s_elect` of one position, `t_ally`, `s_hape`, and a further `d_rop`
or `t_ake` read directly. Every other built-in is given the window's
items, as it is a range's, so values never change. A window keeps at
least half its vector: a smaller part is copied, so a little of a
large array never keeps the whole alive, and a loop that drops one
item at a time copies only when half is gone (one item a drop,
amortized).

| The loop (release build, this container) | Before | After |
| ---------------------------------------- | ------ | ----- |
| DS4's 20,000 reads, `f_irst (k + 100) d_rop p`, of a vector of 64,000 | 9.05 s | 0.06 s |
| a queue of 64,000 popped one by one, `u:p_op (1 d_rop q, t + f_irst q)` | 16.0 s | 0.16 s |

tests/reads.rs guards it too (reads through `K d_rop p`, `K s_elect K
d_rop p`, `(n_eg K) t_ake K d_rop p` and `K t_ake p`), and
xetal-range's tests/agree.rs checks every read of a window against the
built-in on its items, on random vectors of numbers and of characters.

## The higher-order regression, fixed

Making the higher-order built-ins steps of the machine (so a program
can stop inside them and wait for input) had made `t_able` about 2.7
times and `i_nner` about 1.5 times slower than before, as X_eTaL-demos
measured. Two changes undid that and more:

- a first-order built-in operand (`'*`, `'+`, `'r_ight`) is called at
  once, not through the machine, since it runs no code of the user's;
- an operand that is a function of the user's is driven by one small
  state machine for the whole built-in, with nothing allocated per
  element.

Per operand call, counted by the cost guard
(`components/step/crates/xetal-step/tests/cost.rs`), so the same on
every machine:

| Case | Transitions before | after | Allocations before | after |
| ---- | ------------------ | ----- | ------------------ | ----- |
| `t_able` with a built-in | 1.05 | 0 | 6.5 | 0 |
| reduce with a built-in | 2.1 | 0 | 7.1 | 1 |
| `i_nner` with built-ins | 3.9 | 0 | 16.4 | 0.25 |
| `t_able` with a lambda | 10.2 | 10.2 | 11.6 | 7.2 |
| `e_ach` with a lambda | 10.1 | 10.0 | 11.1 | 7.0 |

`bench/inner.xtl` (a 64 by 512 by 64 matrix product, four times) went
from 8.3 s to 0.81 s on the development machine (an Apple M-series
laptop). X_eTaL-demos, built against the fixed version, measured its
own benchmarks against its baseline from before the regression:
`t_able` 82% faster, `i_nner` 86%, its n-body demo 52%, its image
pipeline 55%, Langton's ant 41%, and nothing slower.

The benchmark times now, the baseline `just bench-check` compares
with (`bench/baseline/max.tsv`, the development machine, best of 5):

| Program | ms |
| ------- | -- |
| `bench/int-add.xtl` | 71 |
| `bench/float-mul.xtl` | 94 |
| `bench/reduce.xtl` | 488 |
| `bench/scan.xtl` | 377 |
| `bench/each.xtl` | 154 |
| `bench/table.xtl` | 95 |
| `bench/table-lambda.xtl` | 186 |
| `bench/table-right.xtl` | 62 |
| `bench/inner.xtl` | 811 |
| `bench/matmul.xtl` | 132 |
| `bench/rotate.xtl` | 68 |
| `bench/transpose.xtl` | 122 |
| `bench/life.xtl` | 546 |

## The gate's own speed

The gate comes in three sizes (`scripts/gate.sh`):

- `just gate`, the sample gate: only the checks that run the whole
  pipeline end to end (the goldens, the spec cases, the doc tests, the
  reference, status and data tables, spelling, markdown), all at once
  after one build of the CLI. Measured 2026-10-06: 28 seconds, the
  goldens (190, run in parallel, 15 s) and the spec cases (18 s) the
  longest. Before every commit, merge and push.
- `just gate --affected`: the sample plus the components the change
  touches (`scripts/affected.py` plans it: a changed component gets
  format, clippy and tests; one that builds in changed files its
  tests; one that merely depends on a change is compiled), the browser
  build when the pages' own files changed, the document checks whose
  inputs changed, and sw-checklist. A change to `base`, which
  everything depends on, takes about eight minutes. Before
  `agentrail complete` of a step that changed code.
- `just gate --full`: everything, about 20 minutes (40 on a loaded
  machine). Nightly, and before a release.

Each step of 5 seconds or more prints its time, and the end lists the
slowest three. What the gates would run for some recent changes, of
26 components, under `--affected`:

| Change | Checked | Tested | Compiled | Skipped |
| ------ | ------- | ------ | -------- | ------- |
| a document only | 0 | 0 | 0 | 26 |
| a demo program (Mastermind) | 0 | 1 | 0 | 25 |
| the live demo's engine (macro, web) | 2 | 0 | 7 | 17 |
| the higher-order kernels (hof, step) | 2 | 0 | 14 | 10 |
| a new built-in (base, system) | 2 | 0 | 22 | 2 |

Pages are built in parts (`scripts/build-pages.sh`), each only when
its inputs changed: the live demo, the literate HTML, the doc site,
the poster and the LaTeX gallery; `pages/INPUTS` records a hash per
part, `just pages --all` rebuilds everything. A literate document
alone rebuilds the literate HTML and the gallery; a library rebuilds
the live demo, the literate HTML, the doc site and the gallery; the
poster's template only the poster.
