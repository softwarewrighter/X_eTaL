#!/usr/bin/env bash
# Every crate's manifest has a [lints] table, empty unless the crate
# sets lints (X_eTaL-VizForge's ask VX2). A workspace elsewhere that has
# a [workspace.lints] table and names one of these crates by path gets
# cargo's warning "missing `[lints]` to inherit `[workspace.lints]`" for
# each crate without one; an empty table says that not inheriting is
# meant. Run by the gate.
#   scripts/check-lints.sh          # verify only
#   scripts/check-lints.sh --fix    # append an empty table where missing
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
status=0
for f in $(find components -name Cargo.toml -not -path '*/target/*' | sort); do
    grep -q '^\[package\]' "$f" || continue
    grep -q '^\[lints\]' "$f" && continue
    if [ "${1:-}" = "--fix" ]; then
        printf '\n[lints]\n' >> "$f"
        echo "check-lints: added [lints] to $f"
    else
        echo "check-lints: $f has no [lints] table (scripts/check-lints.sh --fix)"
        status=1
    fi
done
[ "$status" -eq 0 ] && echo "every crate's manifest has a [lints] table"
exit "$status"
