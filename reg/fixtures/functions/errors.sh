#!/usr/bin/env bash
# The refusals of docs/all-about-functions.md: each line of errors.txt
# is a program (" ; " separates its lines), run, with its first error
# line shown. Written under work/functions-errors (this golden's own).
set -u
dir=work/functions-errors
mkdir -p "$dir"
while IFS= read -r e; do
    echo "== $e"
    printf '%s\n' "$e" | sed 's/ ; /\n/g' > "$dir/e.xtl"
    ./target/debug/xetal run "$dir/e.xtl" 2>&1 | head -1
done < reg/fixtures/functions/errors.txt
