#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/zig.sh
cd .deps/bitcoin-spv
unset CARGO_TARGET_DIR
export RUSTFLAGS="-C target-feature=+zba,+zbb,+zbc,+zbs -C debug-assertions=yes --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export TARGET_CC="$root/scripts/riscv-clang" TARGET_AR=llvm-ar
name=ckb-bitcoin-spv-type-lock
mkdir -p "$root/target"
cargo +1.76.0 build --locked --release --target riscv64imac-unknown-none-elf -p "$name" --message-format=json >"$root/target/reference-build.jsonl"
cp "target/riscv64imac-unknown-none-elf/release/$name" "$root/target/upstream.elf"
sha256sum "$root/target/upstream.elf"
name=can-update-without-ownership-lock
cargo +1.76.0 build --locked --release --target riscv64imac-unknown-none-elf -p "$name"
cp "target/riscv64imac-unknown-none-elf/release/$name" "$root/target/update-lock.elf"
sha256sum "$root/target/update-lock.elf"
"$root/scripts/proofs.sh"
