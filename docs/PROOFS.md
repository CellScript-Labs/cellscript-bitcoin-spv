# Bitcoin SPV client and proof engine

The [Type](../client/src/main.cell) selects all five operations. Creation checks
contiguity, counts and the packed first input plus group output count before
reading the info Cell. The [proof engine](../verifier/proofs.rs) then validates
the bootstrap and compares initialized client bytes in order. A failed proof
takes precedence over a malformed client further down the group.

On update, the Type resolves both info positions, enforces ring rotation and
selects a unique typed tip dependency. On reorganization it checks the input
and output ID sets, normalized 112-byte bodies, successor tip, 256-bit
little-endian work comparison under the upstream network flags and the
unique fork dependency. For these two paths the engine applies the header
and MMR update to the selected predecessor using the proof at the absolute
info output index. Reset and destruction finish within the Type.

The [manifest](../client/Cell.toml) pins the EXEC target by data hash.
[Rebuild it](../scripts/proofs.sh) from the RISC-V libraries identified by
the locked [reference build](../scripts/reference.sh). Its checks require
the parent invariants. Only the comparison arm deploys the original Type.
The independent artifact checker covers the parent. The Bitcoin library
and adapter remain trusted.

## Paired VM results

All [25 original fixtures](client.json) and [41 additional fixtures](state.json)
match on numeric exits and packed witness digests. The [tests](../tests/support/client.rs)
include 12 successes, 54 rejections and a separate missing-engine control.
Cases include conflicting failures, reversed groups, wraparound, high IDs
and high work limbs. Join the [profiles](profiles.json) by case name.

| Metric | Rust total | Rust max | CellScript total | CellScript max |
| --- | ---: | ---: | ---: | ---: |
| Type group cycles, 66 | 43,209,596 | 1,555,713 | 6,776,862 | 421,182 |
| Type group instructions, 66 | 21,465,058 | 829,086 | 1,910,727 | 181,959 |
| Type group ECALLs, 66 | 3,033 | 78 | 1,925 | 64 |
| Successful transaction cycles, 12 | 11,206,546 | 1,557,820 | 3,327,025 | 423,289 |
| Packed transaction bytes, 66 | 79,003 | 1,474 | 81,297 | 1,511 |
| Packed witness vector bytes, 66 | 13,160 | 300 | 13,160 | 300 |
| Witness payload bytes, 66 | 11,704 | 272 | 11,704 | 272 |

Group counters include every executed generation. Failed transactions have
no whole-transaction cycle measurement. The harness supplies the extra
37-byte CellDep on 62 paths, including early rejections. Only 23 invoke
the engine. The original 25 fixtures used 13,091,610 group cycles with
the [previous parent](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/tree/89de9e93b95f7eddddbdcc1e8aae385680625c1a).
The same 25 now use 3,522,760. These comparisons measure complete builds,
including changes in linkage and error paths.

| Program | ELF bytes | Occupied CKB | Max stack B | Max touched pages in bytes |
| --- | ---: | ---: | ---: | ---: |
| Original Type | 135,888 | 135,949 | 6,176 | 684,032 |
| CellScript Type | 21,592 | 21,653 | 5,248 | 36,864 |
| EXEC engine | 97,408 | 97,469 | 5,088 | 647,168 |

Together the two code Cells hold 119,000 ELF bytes and occupy 119,122 CKB
with the fixture lock. The signed harness funds each with ELF size plus
100 CKB. Stack and memory peaks belong to individual VM generations.

## Local signed transactions

The [first](signed.json), [repeat](../research/mixed-bundle/repeat.json)
and [current](../research/mixed-bundle/current.json) runs each deployed both
implementations on a fresh local chain. Each side confirmed seven transitions
per run. Each run also recorded 25 Rust and 27 translated rejection checks,
including two translated missing-engine checks. The [cost table](signed-costs.json)
excludes deployments and rejected attempts. The [receipt checks](../node/src/receipts.rs)
repack each transaction and check the observed cycles against the saved report.

| Metric across 21 transactions per arm | Rust total | Rust max | CellScript total | CellScript max |
| --- | ---: | ---: | ---: | ---: |
| Node transaction cycles | 49,221,792 | 3,268,187 | 39,655,177 | 2,156,010 |
| Serialized transaction bytes | 24,510 | 1,559 | 24,954 | 1,559 |
| CellDeps | 48 | 3 | 60 | 4 |
| Packed witness vector bytes | 4,149 | 369 | 4,149 | 369 |
| Witness payload bytes | 3,609 | 341 | 3,609 | 341 |

The additional 444 bytes come from twelve proof dependencies. Distinct
deployments and signatures change hashes and can affect wallet costs.
The [two SDK modes](../research/mixed-bundle/) reproduced each signed
CellScript transaction byte for byte. The recorded reorganization extends
the same header prefix. Competing branches, retargets, live synchronization
and end-to-end RGB++ operation remain outside this evidence.

Follow the [reproduction instructions](../README.md#reproduce) for the
pinned compiler, checker, VM fixtures, saved receipts and SDK replays.
