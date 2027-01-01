#!/usr/bin/env bash
# Build one program of tests/oracle with the pinned Rust library.
# The program is <work directory>/target/release/<name>.
set -euo pipefail
if [[ $# != 2 ]]; then
  echo "usage: $0 <work directory> <oracle name>" >&2
  exit 2
fi
cd "$(dirname "$0")/.."
base=f18ad40f09a0f359a53e21f1a4e8be6f7ad47b17
git init --quiet "$1/rust"
git -C "$1/rust" fetch --quiet --depth 1 https://github.com/HYRMedia-LLC/pvpoke-rust.git "$base"
git -C "$1/rust" checkout --quiet FETCH_HEAD
mkdir -p "$1/rust/src/bin"
cp "tests/oracle/$2.rs" "$1/rust/src/bin/"
channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$1/rust/rust-toolchain.toml")
cd "$1/rust"
RUSTC=$(rustup which --toolchain "$channel" rustc)
export RUSTC
rustup run "$channel" cargo build --locked --release --quiet --bin "$2" --target-dir "$1/target"
