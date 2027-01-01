#!/usr/bin/env bash
# Compare duels with the turn loop on more battles than the unit tests play.
# The tests fail if fewer than 70% of the battles run as duels.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
blood test --release --tag wide --show-output > "$work/out.txt" 2>&1 || { cat "$work/out.txt"; exit 1; }
grep '^CP ' "$work/out.txt" | sort -t ' ' -k 2n
test "$(grep -c '^CP ' "$work/out.txt")" -eq 4
echo "All duels match the turn loop."
