#!/usr/bin/env bash
# Every just recipe runs without error: the file recipes on every demo,
# the others on a sample. A recipe this script does not know fails it,
# so a new recipe gets a smoke test (or a reason to skip) when added.
# Run by scripts/gate.sh.
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
failed=0
check() {
    local out
    if ! out="$("$@" 2>&1 </dev/null)"; then
        printf 'FAIL: %s\n%s\n' "$*" "$out" | head -20
        failed=1
    fi
}
skip() { printf 'skip %-15s %s\n' "$1" "$2"; }
# A program starts with #!; a library (lib/, userlibs/) does not.
program() { head -1 "$1" | grep -q '^#!'; }
# Programs that read typed lines: each is run below with some piped in.
interactive() { case "$1" in demos/tttml-play.xtl | demos/classics/mastermind-play.xtl) ;; *) return 1 ;; esac; }
# Ten guesses: a game ends by then, whatever the code.
guesses='1122\n3344\n5566\n1234\n5612\n3456\n1111\n2222\n3333\n4444\n'
for recipe in $(just --summary); do
    case "$recipe" in
    default | build | tour | life | animate | tttml | diagrams | reference | status | rosetta-check | idioms | asks) check just "$recipe" ;;
    # demos/tttml-play.xtl reads typed moves: the tttml-play check below
    # pipes some in; Mastermind's guesses are piped in here.
    show)
        for f in demos/*.xtl demos/classics/*.xtl demos/leetcode/*.xtl; do program "$f" && ! interactive "$f" && check just show "$f"; done
        check bash -c "printf '$guesses' | just show demos/classics/mastermind-play.xtl"
        ;;
    pp) for f in demos/*.xtl demos/classics/*.xtl demos/leetcode/*.xtl; do check just pp "$f"; done ;;
    slow-show) check just slow-show demos/square.xtl 1 ;;
    run)
        for f in demos/*.xtl demos/classics/*.xtl demos/leetcode/*.xtl; do
            { interactive "$f" || ! program "$f"; } && continue
            flags=$(head -1 "$f" | grep -o -- '--untyped' || true)
            check just run $flags "$f"
        done
        check bash -c "printf '$guesses' | just run demos/classics/mastermind-play.xtl"
        ;;
    eval) check just eval "'+ r_/ 1 2 3" && check just eval --echo "r_ange 3" ;;
    repl) check bash -c "printf '1 + 2\n' | just repl" ;;
    tttml-train) check just tttml-train ;;
    tttml-play) check bash -c "just tttml-train && printf '5\n3\n4\n8\n9\n7\n2\n6\n1\n' | just tttml-play" ;;
    locks) check just locks ;;
    doc) check env XETAL_DOC_OUT=work/doc-smoke just doc ;;
    draw) skip draw "opens a viewer; just run of each demo covers the drawing" ;;
    build-release) skip "$recipe" "the release profile of build (slow)" ;;
    install) skip "$recipe" "writes outside the repository" ;;
    check-live) skip "$recipe" "fetches the live sites (network); run it by hand" ;;
    test | fmt | clippy | reg | gate | test-emacs | check-literate)
        skip "$recipe" "run by the gate itself" ;;
    literate) skip "$recipe" "rewrites docs/literate; check-literate checks it" ;;
    screenshots | videos) skip "$recipe" "regenerates media (vhs)" ;;
    edit) skip "$recipe" "needs a terminal; the editor has its own tests" ;;
    web) skip "$recipe" "a server that runs until stopped; the gate checks the wasm32 build" ;;
    stop-serve) check just "$recipe" ;;
    name-image) skip "$recipe" "regenerates images/name-forms.png (headless Chrome)" ;;
    literate-html) skip "$recipe" "rewrites pages/literate; run by pages" ;;
    pages) skip "$recipe" "rewrites pages/ and the screenshot; run before publishing" ;;
    publish) skip "$recipe" "force-pushes the site to gh-pages from a pushed main; run by hand or by the nightly" ;;
    bench) skip "$recipe" "times the benchmarks (minutes); docs/speed.md records the results" ;;
    bench-check | bench-bless) skip "$recipe" "times the benchmarks against this machine's baseline (minutes)" ;;
    nightly) skip "$recipe" "the full gate (minutes); scheduled" ;;
    rosetta-run) check just rosetta-run ;;
    lints) check just lints ;;
    check-xtln | spot) skip "$recipe" "run by the gate itself (spot is a sample of it)" ;;
    warnings) skip "$recipe" "the gate's clippy covers it; run before every commit" ;;
    toolchain-bump) skip "$recipe" "rewrites rust-toolchain.toml; run by hand after rustup update" ;;
    fonts) skip "$recipe" "fetches fonts (network) and rewrites docs/fonts.md and pages/fonts" ;;
    ui-check | ui-nightly) skip "$recipe" "drives the published sites in a headless browser (network); scheduled" ;;
    install-array-langs) skip "$recipe" "builds two interpreters under tools/bin (minutes); rosetta-run skips without them" ;;
    *)
        printf 'FAIL: no smoke test for recipe %s (add one to %s)\n' "$recipe" "$0"
        failed=1
        ;;
    esac
done
[ "$failed" = 0 ] && echo "just-smoke: every recipe ran"
exit "$failed"
