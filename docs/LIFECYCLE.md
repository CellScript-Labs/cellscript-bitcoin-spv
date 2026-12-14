# Destruction and testnet reset

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/213a5f788133258b73ce1e15c7be669191260dae/docs/LIFECYCLE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

This page covers the original standalone subset. The [five-path client](CLIENT.md) and [signed trials](SIGNED_NODE.md) use another entry.

[Lifecycle Type](../src/lifecycle.cell) reads the original 34-byte [SpvTypeArgs](https://github.com/ckb-cell/ckb-bitcoin-spv/blob/6c3f3d1aa8c109bd1e52b5beb2ed40c5a9c2e949/verifier/schemas/types.mol) from the first group input. The 32-byte unique ID is part of the grouping identity. Its creation is outside this program. The next byte counts clients. The [chain classifier](https://github.com/ckb-cell/ckb-bitcoin-spv/blob/6c3f3d1aa8c109bd1e52b5beb2ed40c5a9c2e949/verifier/src/types/core.rs) selects testnet when the top two bits of the final byte are 10.

In the [reference dispatch](https://github.com/utxostack/ckb-bitcoin-spv-contracts/blob/94f5606bf3a80c201dc1bd341d739c32c1a29198/contracts/ckb-bitcoin-spv-type-lock/src/entry.rs), destruction consumes the info Cell and all clients with no remaining group outputs. Reset requires the same complete group on each side, more than two inputs and testnet flags. Both operations are count-based. Two inputs and two outputs always select update. The translation rejects other operations, including valid creation, update and reorganization transactions. The three controls with malformed state only check rejection.

The [fixture](../tests/replay.rs) includes an unrelated input and output. The Type group uses empty Cell data and empty witnesses. An always-success Lock isolates the Type. Some counts describe states unreachable through bootstrap. The tests make no claim about permission to spend, capacity balance, complete client history or node inclusion.

## Evidence

Run `./scripts/check.sh` as in [README](../README.md). The [reference builder](../scripts/reference.sh) uses the upstream lockfile, Rust 1.76.0, release mode with debug assertions, RISC-V bit manipulation extensions and Zig 0.14.1 for C dependencies. See [measurement definitions](EQUIVALENCE.md) for the host, 100 million cycle limit, stack, page and capacity conventions.

All [21 pairs](lifecycle.json) agree on verdicts, with seven accepts and fourteen rejects. Bad widths, wrong counts and disallowed chains have distinct Rust error codes. The translation returns 5 for the selected failures. The tests pin both codes and both executed ELF digests per row. The replacement changes Script identity. Eight ProofPlan records have zero strict findings at 1f465296.

| Program | ELF bytes | Code Cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Full Rust reference | 135888 | 135949 | 1624425 | 3227940 | 3152 | 679936 |
| Two-operation CellScript subset | 2520 | 2581 | 44463 | 90517 | 2656 | 12288 |

The original ELF also implements Bitcoin verification paths and emits debug logs. These totals describe the listed transactions only. They cannot establish a compiler speedup, a full-client size reduction or an equivalent production replacement. The [RGB++ experiment](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/main/docs/TIME_LOCK.md) uses a different Bitcoin verifier revision. Interoperation remains unverified.
