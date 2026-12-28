#!/usr/bin/env bash
# Run the original library in a temporary crate and compare the public APIs.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
mkdir -p "$work/rust" "$work/src"
git archive "$base" | tar -x -C "$work/rust"
cp tests/oracle/varied.rs "$work/src/main.rs"
cp "$work/rust/rust-toolchain.toml" "$work/"
cat > "$work/Cargo.toml" <<'MANIFEST'
[package]
name = "battle-reference"
version = "0.0.0"
edition = "2024"
[dependencies]
pvpoke-rust = { path = "rust" }
[workspace]
MANIFEST
root=$PWD
(cd "$work" && cargo run --release --quiet -- "$root/data/gamemaster.json") > "$work/rust.txt"
blood build pvpoke_cli.reference.main -o "$work/reference"
"$work/reference" varied > "$work/blood.txt"
cmp "$work/rust.txt" "$work/blood.txt"
echo "All $(awk 'END {print NR}' "$work/rust.txt") varied cases match Rust."
