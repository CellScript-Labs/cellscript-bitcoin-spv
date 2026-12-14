# Bitcoin SPV Contracts evidence · 2026-12-12

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/213a5f788133258b73ce1e15c7be669191260dae/docs/EQUIVALENCE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

This page covers the initial dispatch projection. See [the lifecycle comparison](LIFECYCLE.md) for original-ELF replay. The subsequent [client study](CLIENT.md) and [signed node trials](SIGNED_NODE.md) have distinct coverage and trust assumptions.

## Reference and coverage

[Upstream revision](https://github.com/utxostack/ckb-bitcoin-spv-contracts/tree/94f5606bf3a80c201dc1bd341d739c32c1a29198) · [Entry source](https://github.com/utxostack/ckb-bitcoin-spv-contracts/blob/94f5606bf3a80c201dc1bd341d739c32c1a29198/contracts/ckb-bitcoin-spv-type-lock/src/entry.rs) · [Entry history](https://github.com/utxostack/ckb-bitcoin-spv-contracts/commits/94f5606bf3a80c201dc1bd341d739c32c1a29198/contracts/ckb-bitcoin-spv-type-lock/src/entry.rs)

The selected pin includes the calculate-next-target correction. Dispatch success supplies no evidence for that arithmetic.

The Type group dispatches creation, destruction, client and info updates, partial reorganization or a testnet-only full reset. Fixtures project client count, decoded testnet membership and operation as three bytes. Counts come from actual CKB groups.

The original Rust contract delegates Bitcoin proof semantics to ckb-bitcoin-spv-verifier. Its pinned C standard library and test-data submodules remain separate.

## Experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 12 cases with 5 expected accepts and 7 expected rejections. The test checks all rows against the tracked results. The CellScript source has 33 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2768 | 2829 | 35194 | 49039 | 2752 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

The experiment checks dispatch, creation count and destruction count. It does not validate the Type ID, ordering, bootstrap, flags encoding, Bitcoin headers, difficulty, chain work, inclusion proofs, client rotation or ownership paths.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. This projection makes no claim of Developer or Architect ProtocolBundle acceptance, signed execution of the projection, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
