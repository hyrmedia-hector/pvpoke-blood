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
python3 scripts/compare-scores.py "$work/rust.txt" "$work/blood.txt"
