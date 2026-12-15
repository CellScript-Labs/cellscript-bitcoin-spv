#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Compile against the same locked RISC-V libraries as the reference. Use
# the paths reported by Cargo for this invocation, never a stale glob.
deps=.deps/bitcoin-spv/target/riscv64imac-unknown-none-elf/release/deps
rlib() {
  local paths=()
  mapfile -t paths < <(node - "$1" <<'JS'
const fs = require('fs'), wanted = process.argv[2]
const files = fs.readFileSync('target/reference-build.jsonl','utf8').trim().split('\n')
  .map(JSON.parse).filter(x => x.reason === 'compiler-artifact' && x.target.name.replaceAll('-', '_') === wanted)
  .flatMap(x => x.filenames).filter(x => x.endsWith('.rlib') && x.includes('/riscv64imac-unknown-none-elf/'))
for (const file of files) console.log(file)
JS
  )
  [[ ${#paths[@]} == 1 && -f ${paths[0]} ]] || { echo "Expected one $1 rlib" >&2; return 1; }
  echo "${paths[0]}"
}
std=$(rlib ckb_std)
spv=$(rlib ckb_bitcoin_spv_verifier)
mkdir -p target/artifacts
rustc +1.76.0 verifier/proofs.rs --edition 2021 --target riscv64imac-unknown-none-elf \
  --extern "ckb_std=$std" --extern "ckb_bitcoin_spv_verifier=$spv" -L "dependency=$deps" \
  -C target-feature=+zba,+zbb,+zbc,+zbs -C opt-level=3 -C codegen-units=1 \
  -C strip=symbols -C overflow-checks=yes -C debug-assertions=yes \
  --remap-path-prefix="${CARGO_HOME:-$HOME/.cargo}=/cargo" -o target/artifacts/proofs.elf
