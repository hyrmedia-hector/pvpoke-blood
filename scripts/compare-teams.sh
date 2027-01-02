#!/usr/bin/env bash
# Compare team rankings, similarity scores and traits with the pinned Rust
# commit.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

scripts/rust-reference.sh "$work" teams
blood build --release pvpoke_cli.verify_teams.main -o "$work/teams"
"$work/target/release/teams" data/gamemaster.json > "$work/rust.txt"
"$work/teams" > "$work/blood.txt"
test "$(grep -oE '^[0-9]+ ' "$work/rust.txt" | sort -u | wc -l)" -eq 3000
species=$(python3 -c 'import json; print(len(json.load(open("data/gamemaster.json"))["pokemon"]))')
test "$(grep -cE '^[a-z][a-z0-9_]* [0-9]+ ' "$work/rust.txt")" -eq $((species * 16))
python3 scripts/compare-scores.py "$work/rust.txt" "$work/blood.txt"
