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
"$work/custom" data/gamemaster.json "$work/cases.txt" 1 > "$work/blood.txt"
cmp "$work/rust.txt" "$work/blood.txt"
test "$(cut -d" " -f1 "$work/rust.txt" | sort -u | wc -l)" -eq 4002
errors=$(grep -c '^[0-9]* error: ' "$work/rust.txt")
echo "All $(($(wc -l < "$work/rust.txt") - errors)) rankings and $errors errors match Rust."

# The damage of a form move makes the order of the battles visible.
python3 scripts/form-cases.py data/gamemaster.json 1600 "$work/master.json" > "$work/forms.txt"
"$work/target/release/custom" "$work/master.json" "$work/forms.txt" > "$work/rust-forms.txt"
for workers in 1 4; do
  "$work/custom" "$work/master.json" "$work/forms.txt" "$workers" > "$work/blood-forms.txt"
  cmp "$work/rust-forms.txt" "$work/blood-forms.txt"
done
test "$(cut -d" " -f1 "$work/rust-forms.txt" | sort -u | wc -l)" -eq 1600
errors=$(grep -c '^[0-9]* error: ' "$work/rust-forms.txt")
echo "All $(($(wc -l < "$work/rust-forms.txt") - errors)) rankings with Morpeko in Hangry Mode and $errors errors match Rust."
