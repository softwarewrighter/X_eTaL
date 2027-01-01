# X_eTaL tasks. Recipes call scripts/*.sh, which hold the logic for
# the component workspaces (components/<name>/), so the gate has one
# implementation. `just` alone lists the recipes.

set positional-arguments

# The recipes run the optimized build (programs run about ten times
# faster than in the debug build); scripts/quick-build.sh rebuilds it
# only when a source changed.
# XETAL_JUST_BIN names another binary, which is then not built: the
# goldens of these recipes run the debug binary the gate built, so
# none of them starts a release build of its own (scripts/reg.sh).
xetal := env_var_or_default("XETAL_JUST_BIN", "./target/release/xetal")

# Pictures shown with []S_HOW land in work/draw (gitignored), named after
# the program: demos/classics/life-drawn.xtl draws life-drawn-1.svg, ...
export XETAL_DRAW := env("XETAL_DRAW", "work/draw")

# List the recipes
default:
    @just --list

# Build every component (debug) into the shared target/
build:
    scripts/build-all.sh

# Build every component optimized (target/release/xetal: the run recipes use it)
build-release:
    scripts/build-all.sh --release

# Build optimized and install xetal and x_etal into a PATH directory (for #! scripts)
install dir="~/.local/bin": build-release
    #!/usr/bin/env bash
    set -euo pipefail
    dest="${1:-$HOME/.local/bin}"
    dest="${dest/#\~/$HOME}"
    mkdir -p "$dest"
    # A new file, not one overwritten in place: macOS kills a binary whose
    # signature it cached for the old contents ("zsh: killed").
    rm -f "$dest/xetal"
    cp target/release/xetal "$dest/xetal"
    ln -sf xetal "$dest/x_etal"
    echo "installed $dest/xetal ($(target/release/xetal --version | head -1))"

# The never-deferred checks: no build warning and clippy -D warnings, every component or those named
warnings *components:
    scripts/check-warnings.sh {{components}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}

# Run every component's tests
test:
    for c in $(scripts/components.sh); do (cd components/$c && cargo test -q --workspace) || exit 1; done

# Format every component
fmt:
    for c in $(scripts/components.sh); do (cd components/$c && cargo fmt --all); done

# Lint every component (warnings are errors)
clippy:
    for c in $(scripts/components.sh); do (cd components/$c && cargo clippy -q --all-targets --all-features -- -D warnings) || exit 1; done

# Run the reg-rs CLI goldens in reg/
reg:
    scripts/reg.sh run

# Check (or with --fix, regenerate) the component Cargo.lock files
locks *args:
    scripts/check-locks.sh "$@"

# Check (or with --fix, add) the [lints] table of every crate's manifest
lints *args:
    scripts/check-lints.sh "$@"

# The gate: sample (end to end, about 30 s) by default; --affected adds what the change touches; --full everything
gate *FLAGS:
    scripts/gate.sh {{FLAGS}}

# A spot check after a push: a random fifth of the goldens (SPOT=N or all) and the spec cases; does not gate
spot:
    scripts/spot-check.sh

# Start the interactive session
repl: _quiet-build
    @{{xetal}} repl

# Type-check and run a script, flags first: just run --echo demos/tour.xtl
run +args: _quiet-build
    @{{xetal}} run "$@"

# Evaluate an expression, flags first: just eval --echo "'+ r_/ 1 2 3"
eval +args: _quiet-build
    #!/usr/bin/env bash
    {{xetal}} eval "${@:1:$#-1}" -e "${@: -1}"

# The language tour: every feature, commented, each line with its output
tour: _quiet-build
    @{{xetal}} run --echo demos/tour.xtl

# Run a file as a notebook: each statement pretty-printed, then its output (#! flags such as --untyped apply)
show file: _quiet-build
    @scripts/show.sh "$1"

# A notebook run that pauses after each statement (ms, default 500): for watching or recording
slow-show file delay="500": _quiet-build
    @scripts/show.sh "$1" "$2"

# The Emacs mode and Org Babel language, with ERT in a batch Emacs (skipped without Emacs)
test-emacs: build
    #!/usr/bin/env bash
    set -euo pipefail
    emacs=${EMACS:-}
    [ -n "$emacs" ] || ! command -v emacs >/dev/null 2>&1 || emacs=emacs
    [ -n "$emacs" ] || [ ! -x /Applications/Emacs.app/Contents/MacOS/Emacs ] || emacs=/Applications/Emacs.app/Contents/MacOS/Emacs
    if [ -z "$emacs" ]; then echo "test-emacs: no Emacs; skipped"; exit 0; fi
    "$emacs" --batch -Q -L docs/emacs -l docs/emacs/test/xetal-tests.el -f ert-run-tests-batch-and-exit

# Run the literate documents (docs/literate/*.org), recording each block's result
literate:
    scripts/literate.sh

# The literate documents' recorded results are current
check-literate:
    scripts/literate.sh --check

# The .xtln reader and xetal run agree on every case and written form (XN1)
check-xtln:
    scripts/check-xtln.sh

# Draw images/name-forms.png, the name every way (docs/name.md, the live demo's Help)
name-image:
    scripts/name-image.sh

# The font comparison: fetch the pinned fonts, measure them, write docs/fonts.md, pages/fonts/ and images/fonts-*.png
fonts:
    scripts/fonts.py

# Export the literate documents to HTML under pages/literate/ (with an index page)
literate-html:
    scripts/literate-html.sh

# Build pages/ (local, untracked; `just publish` puts it on gh-pages): only the parts whose inputs changed; `just pages --all` rebuilds everything
pages *PARTS:
    scripts/build-pages.sh {{PARTS}}

# Publish the site: pages/ as one orphan commit force-pushed to gh-pages (from a clean, pushed main; `--dry-run` makes the commit without pushing)
publish *ARGS:
    scripts/publish-pages.sh {{ARGS}}

alias serve := web

# Stop a trunk serve left running (it rebuilds on every change and slows every build and gate)
stop-serve:
    scripts/check-busy.sh --stop

# Serve the live demo locally (http://127.0.0.1:8490/), rebuilt when a source changes
web:
    cd components/web/crates/xetal-web && trunk serve --release --port 8490 --address 127.0.0.1

# The nightly full gate: pull main, run everything, keep the log, open an issue on failure
nightly:
    scripts/nightly.sh

# The UI tests of the published live demos in a headless browser (docs/ui-nightly.md)
ui-check *ARGS:
    uv run --no-project --with playwright python scripts/ui-check.py {{ARGS}}

# The nightly UI tests: pull main, run them, keep the log, open an issue on failure
ui-nightly:
    scripts/ui-nightly.sh

# Time the benchmarks (bench/*.xtl and three demos), best of RUNS, as a table for docs/speed.md
bench RUNS="3":
    scripts/bench.sh {{RUNS}}

# Check the benchmarks against this machine's baseline: fails when one is more than 15% slower
bench-check RUNS="5":
    scripts/bench-check.sh {{RUNS}}

# Record this machine's benchmark baseline (blessing a slowdown needs the user's approval)
bench-bless RUNS="5":
    scripts/bench-check.sh --bless {{RUNS}}

# Regenerate docs/asks.md (the sibling repos' asks and their state here), running each repro
asks: _quiet-build
    scripts/py scripts/asks.py

# Build the documentation site of lib/ and two programs (xetal doc) into pages/doc
doc: _quiet-build
    scripts/doc-site.sh

# Regenerate docs/status.md (what works today) from the catalog, decisions, spec cases and libraries
status:
    scripts/py scripts/status.py

# Check the Rosetta stone's data: names, keys, and every X_eTaL cell runs
rosetta-check: _quiet-build
    scripts/py scripts/rosetta-check.py
    scripts/py scripts/rosetta-run.py

# Run the stone's BQN and Uiua cells in their own interpreters (tools/bin; `just install-array-langs` builds them); --bless records the outputs
rosetta-run *ARGS:
    scripts/py scripts/rosetta-run.py {{ARGS}}

# Build CBQN and Uiua 0.19.1 under tools/bin for just rosetta-run (nothing installed outside the repository)
install-array-langs:
    scripts/install-array-langs.sh

# Regenerate docs/idioms.md from docs/idioms.template.md and the stone's data
idioms:
    scripts/py scripts/idioms.py

# Are the live demos live? Fetch every github.io link in the six repositories' READMEs (network)
check-live:
    scripts/py scripts/check-live.py

# Regenerate docs/reference.md (every built-in, its examples run) from docs/reference/builtins.ref
reference: _quiet-build
    scripts/py scripts/reference.py

# Regenerate the annotated diagrams (images/*-annotated.svg) from docs/diagrams/*.notes
diagrams:
    scripts/diagrams.sh

# Regenerate the README / docs images (vhs, ImageMagick)
screenshots:
    scripts/screenshots.sh

# Regenerate the videos (vhs, ffmpeg, gif2webp)
videos:
    scripts/videos.sh

# Pretty-print a file like cat: decorated and highlighted (errors in red)
pp file: _quiet-build
    @{{xetal}} render --color "$1"

# Edit a file with the live decorated view: just edit demos/life.xtl
edit file: _quiet-build
    @{{xetal}} edit "$1"

# Life: a blinker and a glider, stepped (demos/life.xtl)
life: _quiet-build
    @{{xetal}} run demos/life.xtl

# TTTML: a machine that learns tic-tac-toe by playing itself, as a notebook (optimized build)
tttml: _quiet-build
    @{{xetal}} run --echo demos/tttml.xtl

# TTTML part 1: learn tic-tac-toe by playing itself and save the model in work/
tttml-train: _quiet-build
    @{{xetal}} run demos/tttml-train.xtl

# TTTML part 2: play the saved model (run tttml-train first); you are X
tttml-play: _quiet-build
    @{{xetal}} run demos/tttml-play.xtl

# Play the rotate demo (demos/rotate.xtl) as an animation
animate: _quiet-build
    #!/usr/bin/env bash
    {{xetal}} run demos/rotate.xtl | awk -v RS= '{ printf "\033[H\033[2J%s\n", $0; system("sleep 0.4") }'

_quiet-build:
    @scripts/quick-build.sh

# Run a program that draws ([]S_HOW), then open its first picture in the browser
draw file: _quiet-build
    @{{xetal}} run "$1"
    @scripts/open-picture.sh "$XETAL_DRAW/$(basename "$1" .xtl)-1.svg"

