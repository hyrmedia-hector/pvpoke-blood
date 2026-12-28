#!/usr/bin/env bash
# Generate diagnostics with the pinned Rust library and its locked dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=2419423a84657426c4c47f61d2dabcf6bd6e3835
git archive "$base" | tar -x -C "$work"
mkdir -p "$work/src/bin"
cp tests/oracle/json.rs "$work/src/bin/json.rs"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust-toolchain.toml")
rustup run "$channel" rustc --edition 2024 tests/oracle/unicode.rs -o "$work/unicode"
"$work/unicode" > "$work/unicode.blood"
cmp engine/json_unicode.blood "$work/unicode.blood"
(
  cd "$work"
  RUSTC=$(rustup which --toolchain "$channel" rustc)
  export RUSTC
  rustup run "$channel" cargo run --quiet --locked --bin json
) > "$work/cases.jsonl"
test -s "$work/cases.jsonl"
blood build pvpoke_cli.verify_json.main -o "$work/verify_json"
"$work/verify_json" "$work/cases.jsonl"
