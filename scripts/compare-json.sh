#!/usr/bin/env bash
# Generate diagnostics and trimmed JSON with the pinned Rust library.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
scripts/rust-reference.sh "$work" json
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$work/rust/rust-toolchain.toml")
rustup run "$channel" rustc --edition 2024 tests/oracle/unicode.rs -o "$work/unicode"
"$work/unicode" > "$work/unicode.blood"
cmp engine/json_unicode.blood "$work/unicode.blood"
"$work/target/release/json" > "$work/cases.jsonl"
test -s "$work/cases.jsonl"
blood build pvpoke_cli.verify_json.main -o "$work/verify_json"
"$work/verify_json" "$work/cases.jsonl"
