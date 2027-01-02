#!/usr/bin/env bash
# Compare the seeded AI battles of scripts/verify-training.sh with the pinned
# Rust commit: each result, and the state at each observer call.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

scripts/rust-reference.sh "$work" training
blood build --release pvpoke_cli.verify_training.main -o "$work/training"
"$work/target/release/training" data/gamemaster.json > "$work/rust.txt"
"$work/training" 0 4000 shared > "$work/blood.txt"
cmp "$work/rust.txt" "$work/blood.txt"
test "$(wc -l < "$work/rust.txt")" -eq 4000
echo "All 4000 training battles match Rust."
