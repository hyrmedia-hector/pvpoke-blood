#!/usr/bin/env bash
# Compare small rankings that have custom moves with the pinned Rust commit.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

scripts/rust-reference.sh "$work" custom
blood build --release pvpoke_cli.verify_custom.main -o "$work/custom"
python3 scripts/custom-cases.py data/gamemaster.json 4000 > "$work/cases.txt"
"$work/target/release/custom" data/gamemaster.json "$work/cases.txt" > "$work/rust.txt"
"$work/custom" "$work/cases.txt" > "$work/blood.txt"
cmp "$work/rust.txt" "$work/blood.txt"
test "$(cut -d" " -f1 "$work/rust.txt" | sort -u | wc -l)" -eq 4002
errors=$(grep -c '^[0-9]* error: ' "$work/rust.txt")
echo "All $(($(wc -l < "$work/rust.txt") - errors)) rankings and $errors errors match Rust."
