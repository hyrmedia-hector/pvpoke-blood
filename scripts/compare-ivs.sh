#!/usr/bin/env bash
# Compare IV spreads with the Rust library at the fork point.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
git archive "$base" | tar -x -C "$work"
mkdir -p "$work/src/bin"
cp tests/oracle/ivs.rs "$work/src/bin/ivs.rs"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust-toolchain.toml")
(
    cd "$work"
    RUSTC=$(rustup which --toolchain "$channel" rustc)
    export RUSTC
    rustup run "$channel" cargo run --quiet --locked --release --bin ivs -- "$root/data/gamemaster.json"
) > "$work/rust.txt"
blood build --release pvpoke_cli.verify_ivs.main -o "$work/ivs"
"$work/ivs" > "$work/blood.txt"
test -s "$work/rust.txt"
cmp "$work/rust.txt" "$work/blood.txt"
awk '{queries += 6; spreads += NF - 7} END {print queries, "IV queries and", spreads, "spreads match Rust."}' "$work/rust.txt"
