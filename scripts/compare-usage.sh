#!/usr/bin/env bash
# Compare move usage with the Rust library at the fork point.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
git archive "$base" | tar -x -C "$work"
mkdir -p "$work/src/bin"
cp tests/oracle/usage.rs "$work/src/bin/usage.rs"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust-toolchain.toml")
(
    cd "$work"
    RUSTC=$(rustup which --toolchain "$channel" rustc)
    export RUSTC
    rustup run "$channel" cargo run --quiet --locked --release --bin usage -- "$root/data/gamemaster.json"
) > "$work/rust.txt"
blood build --release pvpoke_cli.verify_usage.main -o "$work/usage"
"$work/usage" > "$work/blood.txt"
test -s "$work/rust.txt"
cmp "$work/rust.txt" "$work/blood.txt"
echo "All $(awk 'END {print NR}' "$work/rust.txt") move usage cases match Rust."
