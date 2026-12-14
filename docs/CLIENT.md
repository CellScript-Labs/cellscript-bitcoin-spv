# SPV client on five operation paths

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/213a5f788133258b73ce1e15c7be669191260dae/docs/CLIENT.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

[CellScript source](../client/src/main.cell) · [verifier contract](../client/Cell.toml) · [test cases](../tests/support/client.rs) · [measurements](client.json) · [signed transactions](SIGNED_NODE.md)

The [upstream Type](https://github.com/utxostack/ckb-bitcoin-spv-contracts/blob/94f5606bf3a80c201dc1bd341d739c32c1a29198/contracts/ckb-bitcoin-spv-type-lock/src/entry.rs) groups inputs and outputs by the executing Script hash. The client package implements operation selection on those groups. It reads the 34-byte arguments in the serialized Type, including the client count and flags. The package uses the original state and witness formats.

| Branch | CellScript checks | Remaining trust |
| --- | --- | --- |
| Creation | Group cardinality, absolute adjacency, one-byte zero tip, 113-byte clients and consecutive identifiers | Full upstream check including unique ID, height, header, proof of work, initial digest and exact client bytes |
| Update | Two inputs and two outputs take priority | Upstream rotation, tip dependency, output state and Bitcoin proof |
| Reorganization | Equal group sizes between two and the complete group, exclusive | Upstream identifier set, work policy, fork client, proof and new state |
| Reset | Equal complete groups, more than two pairs, testnet flags | Native, matching the reference count-based policy |
| Destruction | Complete group consumed, zero group outputs | Native, matching the reference count-based policy |

On the first three paths the parent locates the **entire upstream ELF** by data hash and replaces itself through EXEC. The Rust program repeats dispatch and validates the original transaction. Its internal semantics remain trusted. The test exercises shared verification code on these paths. Agreement there provides limited independent evidence. The translated deployment needs a new Script identity and an additional code dependency for these operations. A missing verifier is rejected in a separate translated-only control. The [older two-operation study](LIFECYCLE.md) retains a distinct ELF and corpus.

## Fixtures

The [fixture generator](../src/vectors.rs) derives the client bytes and witness payloads independently of the upstream library. The three [header files](../fixtures/headers) begin at height 828,576 on a difficulty boundary. For this small chain the compact target stays at 0x1703ba5d. Per-header work is floor(2^256 / (target + 1)). The fixture uses the fixed work value, hashes each header twice with SHA-256, serializes a leaf digest and builds the two- and three-leaf roots. The previous peak for either extension is the first leaf. A second fixture reconstructs the testnet3 genesis header and checks its known digest.

The client group starts with one info Cell pointing to client 0 and three clients at the first header. The update rotates to client 1 at 828,577 using client 0 as a dependency. Reorganization uses client 2 as the fork point and replaces clients 0 and 1 with states at 828,578. The branch reuses the same prefix and shows greater work. A competing fork, a retarget transition, deep rollback, testnet storms and long synchronization remain untested. These tests authenticate no particular RGB++ state or Bitcoin transaction.

## Isolated measurements

Run `./scripts/check.sh` following the [setup](../README.md). The harness fixes the first input outpoint, derives the ID from its packed input and the little-endian 64-bit group size, supplies the same witnesses to both arms and uses always-success Locks for isolation. Code uses Data2. The 100,000,000-cycle ceiling and [cost conventions](EQUIVALENCE.md) apply. The checker validates the compiler's sidecars and records no semantic equivalence claim. The client has 69 source lines excluding blanks and full-line comments, 24 ProofPlan records and zero strict findings at compiler `1f465296`. This count excludes the full external Rust program.

All 25 pairs agree on verdicts, with eight accepts and seventeen rejections. Six fail with different numeric codes. Cases include a shifted first output, an interleaved group, a reversed update pair with witness at index one, bad client state, failure of proof of work, changed MMR peak, absent dependencies, equal work, and partial destruction. Both the full Script transaction verdict and the isolated Type result are checked. The harness pins each executed ELF digest, the number of VM generations, witness digest, cost and exit. Adding a verifier dependency increases serialized transaction length by 37 bytes.

| Accepted example | Rust Type cycles | Client Type cycles including EXEC | Difference |
| --- | ---: | ---: | ---: |
| Bootstrap | 725,385 | 832,336 | +106,951 |
| Advance | 756,059 | 872,689 | +116,630 |
| Reorganize | 1,555,149 | 1,673,310 | +118,161 |
| Reset | 314,455 | 9,041 | −305,414 |
| Destroy | 203,721 | 6,775 | −196,946 |

| Executable | ELF bytes | Minimum code Cell CKB | Maximum observed stack bytes | Maximum touched guest bytes |
| --- | ---: | ---: | ---: | ---: |
| Original or delegated Rust | 135,888 | 135,949 | 6,176 | 684,032 |
| CellScript parent | 6,496 | 6,557 | 3,216 | 16,384 |

Deploying both programs from scratch costs 142,506 CKB in the modeled code Cells. The signed trials reserve extra capacity. EXEC replaces the parent, so the two guest high-water measurements refer to separate generations. Neither predicts host peak memory. The original includes diagnostic logging. Branch-specific results cannot establish a general optimization or production compatibility.
