#!/usr/bin/env bash
# The pre-commit gate, in three sizes.
#   scripts/gate.sh              sample: the end-to-end checks only, in
#                                parallel (goldens, spec cases, doc tests,
#                                reference, status, data tables, spelling,
#                                markdown); about a minute. Before every
#                                commit, merge and push.
#   scripts/gate.sh --affected   the sample plus the components the change
#                                touches (scripts/affected.py plans it:
#                                check, test, compile), the browser build and
#                                the document checks whose inputs changed.
#                                Before agentrail complete of a code step.
#   scripts/gate.sh --full       everything. Nightly (scripts/nightly.sh),
#                                before a release.
# Every step of 5 seconds or more prints its time; the end lists the
# slowest three. "Changed" is measured from the merge base with
# origin/main (GATE_BASE names another).
set -euo pipefail
# The end-to-end checks run in parallel and the goldens open hundreds of
# files at once: raise the per-process limit (macOS defaults to 256).
ulimit -n 4096 2>/dev/null || true
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
mode=sample
case "${1:-}" in
    --full) mode=full ;;
    --affected) mode=affected ;;
    "") ;;
    *) echo "usage: scripts/gate.sh [--affected|--full]" >&2; exit 2 ;;
esac
started=$SECONDS
since=$SECONDS
times=""
last="start"
# A step's heading; the step before it is timed.
step() {
    if [ $((SECONDS - since)) -ge 5 ]; then printf '    (%ss)\n' $((SECONDS - since)); fi
    times="$times$((SECONDS - since)) $last\n"
    since=$SECONDS
    last="$*"
    printf '\n==> %s\n' "$*"
}

source scripts/components.sh

plan=""
if [ "$mode" = affected ]; then
    scripts/py scripts/affected.py --self-test
    plan="$(scripts/py scripts/affected.py)"
fi
# Whether the gate does this (a line of the plan): the full gate does
# all, the sample gate none of the planned steps.
does() { case "$mode" in full) true ;; sample) false ;; *) grep -qx "$1" <<< "$plan" ;; esac; }

step "nothing else is building here"
scripts/check-busy.sh
step "no conflict markers"
scripts/check-markers.sh --self-test
scripts/check-markers.sh
step "Cargo.lock consistency"
scripts/check-locks.sh
scripts/check-lints.sh
scripts/check-modes.sh
# Stale pages are a warning in every gate: the nightly rebuilds and
# publishes them after its full gate (CLAUDE.md, release train).
scripts/check-pages.sh || echo "check-pages: a warning; the nightly rebuilds pages/ (just pages by hand)"
# Structure in every gate (it takes a fraction of a second), so a merged
# lane cannot leave a function or module over its limit.
step "sw-checklist (structure)"
checklist="$(sw-checklist . 2>&1)" || { echo "$checklist"; exit 1; }
echo "$checklist" | tail -1
if ! echo "$checklist" | grep -q ' 0 failed'; then
    sw-checklist -v . 2>&1 | grep FAIL
    exit 1
fi
# Rust doc-tests (rustdoc compiles each crate's examples, about 40 s a
# component, for a handful of examples) run in the full gate only.
tests=(--lib --bins --tests)
if [ "$mode" = full ]; then tests=(); fi
skipped=0
for c in "${COMPONENTS[@]}"; do
    if does "check $c"; then
        step "components/$c: fmt --check, clippy -D warnings, test"
        (
            cd "components/$c"
            cargo fmt --all -- --check
            cargo clippy -q --all-targets --all-features -- -D warnings
            cargo test -q --workspace ${tests[@]+"${tests[@]}"}
        )
    elif does "test $c"; then
        step "components/$c: test (files it builds in or tests against changed)"
        (cd "components/$c" && cargo test -q --workspace ${tests[@]+"${tests[@]}"})
    elif does "build $c"; then
        step "components/$c: compiles (it depends on what changed)"
        (cd "components/$c" && cargo check -q --workspace)
    else
        skipped=$((skipped + 1))
    fi
done
if does "flag wasm"; then
    step "the live demo's engine and the Rosetta page build for the browser (wasm32)"
    (cd components/web && cargo check -q --target wasm32-unknown-unknown)
    (cd components/rosetta && cargo check -q --target wasm32-unknown-unknown)
fi
# The goldens and the rest run target/debug/xetal: built here, so it is
# current whatever the component plan did. The sample gate builds only
# that: the reference and asks checks take the debug binary through
# XETAL_BIN, so a change low in the stack is compiled once, not twice
# (the user, 2026-10-20). The affected and full gates build release too,
# for the literate documents and the pages.
if [ "$mode" = sample ]; then
    step "the CLI (debug) for the end-to-end checks"
    (cd components/cli && cargo build -q -p xetal-cli)
    export XETAL_BIN="$root/target/debug/xetal"
else
    step "the CLI (debug and release) for the end-to-end checks"
    (cd components/cli && cargo build -q -p xetal-cli && cargo build -q --release -p xetal-cli)
fi
export GATE_BUILT=1
# The end-to-end checks share nothing once the CLI is built: all at once,
# each to its own log, reported in order when all are done.
step "end-to-end checks, in parallel: goldens, spec cases, doc tests, reference, status, data tables, .xtln reader, spelling, markdown"
logs="$(mktemp -d "${TMPDIR:-/tmp}/gate.XXXXXX")"
run() { local name="$1"; shift; ( set +e; started_at=$SECONDS; "$@" > "$logs/$name" 2>&1; echo "$? $((SECONDS - started_at))" > "$logs/$name.status" ) & }
doctests() { for f in lib/*.xtl lib/*.xtlm; do target/debug/xetal doc --test "$f" || return 1; done; echo "doc tests: lib/ passes"; }
run goldens scripts/reg.sh run
run spec bash -c 'cd components/cli && cargo test -q -p xetal-cli --test spec'
run doctests doctests
run reference scripts/py scripts/reference.py --check
run status scripts/py scripts/status.py --check
run rosetta bash -c 'scripts/py scripts/rosetta-check.py --self-test && scripts/py scripts/rosetta-check.py'
run rosettarun scripts/py scripts/rosetta-run.py
run idioms bash -c 'scripts/py scripts/idioms.py --self-test && scripts/py scripts/idioms.py --check'
run spelling bash -c 'scripts/py scripts/check-spelling.py --self-test && scripts/py scripts/check-spelling.py'
run xtln scripts/check-xtln.sh
run markdown sw-markdown-checker -f README.md
wait
failed=0
for name in goldens spec doctests reference status rosetta rosettarun idioms xtln spelling markdown; do
    read -r code took < "$logs/$name.status"
    printf '    %-10s %3ss  %s\n' "$name" "$took" "$(tail -1 "$logs/$name" | cut -c1-100)"
    if [ "$code" -ne 0 ]; then failed=1; printf '\n--- %s failed:\n' "$name"; tail -40 "$logs/$name"; fi
done
rm -rf "$logs"
[ "$failed" -eq 0 ] || { echo "gate: an end-to-end check failed"; exit 1; }
if does "flag smoke"; then
    step "every just recipe runs (scripts/just-smoke.sh)"
    smoke="$(scripts/just-smoke.sh 2>&1)" || { echo "$smoke"; exit 1; }
    echo "$smoke" | tail -1
fi
if does "flag emacs"; then
    step "Emacs mode and org-babel (ERT; skipped without Emacs)"
    emacs_out="$(just test-emacs 2>&1)" || { echo "$emacs_out"; exit 1; }
    echo "$emacs_out" | grep -E "Ran [0-9]+ tests|skipped" || true
fi
if does "flag asks"; then
    step "asks ledger (docs/asks.md, each repro run)"
    scripts/py scripts/asks.py --check
fi
if does "flag diagrams"; then
    step "annotated diagrams (docs/diagrams)"
    scripts/diagrams.sh --check
    scripts/latex-gallery.sh
fi
if does "flag literate"; then
    step "literate documents (docs/literate)"
    docs=""
    if [ "$mode" = fast ]; then docs="$(scripts/py scripts/affected.py --literate)"; fi
    # shellcheck disable=SC2086
    scripts/literate.sh --check $docs
fi
# README.md stays ASCII (images for any glyph). Other docs may hold
# Unicode (APL glyphs render on GitHub; HTML character references in
# code blocks do not), so only the README is checked while the rule
# and the checker are settled with the user.
step "done"
printf 'slowest steps:\n'; printf "$times" | sort -n -r | head -3 | sed 's/^/    /'
if [ "$mode" = affected ]; then
    printf 'affected gate: %s of %s components skipped (unaffected)\n' "$skipped" "${#COMPONENTS[@]}"
fi
printf 'gate: all checks passed (%s, %ss)\n' "$mode" $((SECONDS - started))
