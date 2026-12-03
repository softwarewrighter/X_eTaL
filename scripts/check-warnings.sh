#!/usr/bin/env bash
# The two checks never deferred before a commit or push (CLAUDE.md):
# in every component (or those named), `cargo build --all-targets`
# with no warning and `cargo clippy --all-targets --all-features --
# -D warnings`; components/web's clippy also for wasm32. Prints each
# warning or error with its component and fails if there is one.
#   scripts/check-warnings.sh            # every component
#   scripts/check-warnings.sh eval cli   # these components
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$root/scripts/components.sh"
[ $# -gt 0 ] && COMPONENTS=("$@")
found=0
report() { # component, label, cargo output
    local hits
    hits=$(grep -E '^(warning|error)' <<<"$3" | grep -v '^error: could not compile')
    if [ -n "$hits" ]; then
        sed "s|^|$1 $2: |" <<<"$hits"
        found=1
    fi
}
for c in "${COMPONENTS[@]}"; do
    echo "==> components/$c"
    cd "$root/components/$c" || exit 1
    report "$c" build "$(cargo build --all-targets 2>&1)"
    report "$c" clippy "$(cargo clippy --all-targets --all-features -- -D warnings 2>&1)"
    if [ "$c" = web ]; then
        report "$c" wasm32 "$(cargo clippy --target wasm32-unknown-unknown --all-features -- -D warnings 2>&1)"
    fi
done
if [ "$found" -ne 0 ]; then
    echo "check-warnings: warnings found; fix them (never #[allow]) before committing" >&2
    exit 1
fi
echo "check-warnings: no warnings ($(rustc --version))"
