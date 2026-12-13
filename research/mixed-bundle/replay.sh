#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=research/mixed-bundle
./scripts/prepare.sh
if [[ ! -f target/upstream.elf ]]; then
    ./scripts/reference.sh
fi
"$lab/prepare.sh" "$1" "$2"
shift 2
export CARGO_TARGET_DIR="$PWD/target/mixed-build"
export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"
cargo build --locked --manifest-path "$lab/Cargo.toml" --example cellc
cargo run --locked --manifest-path "$lab/Cargo.toml"
cmp "$lab/evidence.json" target/mixed-review/evidence.json
node "$lab/check.mjs"
for name in repeat current; do
    cargo run --locked --manifest-path "$lab/Cargo.toml" -- "$lab/$name.json"
    cmp "$lab/$name-review.json" target/fresh-review/evidence.json
    node "$lab/check.mjs" "$lab/$name.json"
done
log=$(mktemp "$PWD/target/verification.XXXXXXXX")
"$lab/verify.sh" "$@" | tee "$log"
if [[ ${1:-} == --live ]]; then
    fresh=$(sed -n 's/^Fresh receipts //p' "$log")
    test -f "$fresh"
    cargo run --locked --manifest-path "$lab/Cargo.toml" -- "$fresh"
    node "$lab/check.mjs" "$fresh"
fi
