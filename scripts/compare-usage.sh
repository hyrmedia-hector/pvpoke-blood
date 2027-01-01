#!/usr/bin/env bash
# Compare move usage with the Rust library at the pinned commit.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
scripts/rust-reference.sh "$work" usage
"$work/target/release/usage" data/gamemaster.json > "$work/rust.txt"
blood build --release pvpoke_cli.verify_usage.main -o "$work/usage"
"$work/usage" > "$work/blood.txt"
test -s "$work/rust.txt"
cmp "$work/rust.txt" "$work/blood.txt"
echo "All $(awk 'END {print NR}' "$work/rust.txt") move usage cases match Rust."
