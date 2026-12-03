#!/usr/bin/env bash
# XN1: a .xtln file is X_eTaL, and the reader (xetal data) agrees with
# the evaluator. For every .xtln the reader accepts, here the cases in
# demos/xtln/cases and every .xtln form the converters write (the
# "== xtln" section of each reg/xtln-*.out), it checks that
#   xetal data --types FILE   is   xetal type FILE, and
#   xetal data FILE           is   xetal run of FILE with each entry's
#                                  name and value printed after it.
# hostile.xtln is refused by the reader, and is never run here.
#   scripts/check-xtln.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
x=./target/debug/xetal
[ -x "$x" ] || (cd components/cli && cargo build -q -p xetal-cli)
dir=work/check-xtln
mkdir -p "$dir"
for out in reg/xtln-*.out; do
    awk '/^== xtln$/ {on = 1; next} /^== / {on = 0} on' "$out" \
        > "$dir/$(basename "$out" .out).xtln"
done
status=0 count=0
check() {
    local f=$1 base
    base="$dir/$(basename "$f" .xtln)"
    if ! "$x" data --types "$f" > "$base.types" 2> "$base.err"; then
        echo "check-xtln: the reader refuses $f:"; cat "$base.err"; status=1; return
    fi
    "$x" type "$f" > "$base.type" 2>&1 || true
    diff -u "$base.type" "$base.types" > "$base.diff" ||
        { echo "check-xtln: $f: types differ (xetal type, xetal data --types)"; cat "$base.diff"; status=1; }
    { cat "$f"; echo
      cut -d' ' -f1 "$base.types" | while read -r n; do printf '"%s"\n%s\n' "$n" "$n"; done
    } > "$base.xtl"
    "$x" data "$f" > "$base.data"
    "$x" run "$base.xtl" > "$base.run" 2>&1 || true
    diff -u "$base.run" "$base.data" > "$base.diff" ||
        { echo "check-xtln: $f: values differ (xetal run, xetal data)"; cat "$base.diff"; status=1; }
    count=$((count + 1))
}
for f in demos/xtln/cases/*.xtln "$dir"/xtln-*.xtln; do
    case "$(basename "$f")" in hostile.xtln) continue ;; esac
    [ -s "$f" ] || continue
    check "$f"
done
[ "$status" = 0 ] && echo "xtln: the reader and xetal run agree on $count files (XN1)"
exit "$status"
