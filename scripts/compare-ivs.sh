#!/usr/bin/env bash
# Compare IV spreads with the Rust library at the pinned commit.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
scripts/rust-reference.sh "$work" ivs
"$work/target/release/ivs" data/gamemaster.json > "$work/rust.txt"
blood build --release pvpoke_cli.verify_ivs.main -o "$work/ivs"
"$work/ivs" > "$work/blood.txt"
test -s "$work/rust.txt"
cmp "$work/rust.txt" "$work/blood.txt"
awk '{queries += 6; spreads += NF - 7} END {print queries, "IV queries and", spreads, "spreads match Rust."}' "$work/rust.txt"
