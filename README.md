# Bitcoin SPV Contracts in CellScript

The default 0.40 build adds the [update Lock](src/update_lock.cell) alongside the client. [18 paired cases](docs/update-lock.json) cover matching and conflicting proofs, missing and malformed witnesses, conservation, arithmetic overflow and output Type restrictions. These isolated Lock comparisons are separate from the [signed client replay](docs/signed.json). Creation, update and reorganization still execute the pinned Rust verifier. See the [cost breakdown](docs/DEFAULT.md).

## Earlier studies

[Signed replay on 0.40](research/checked-v17/) covers 3 entries and 75 proof records in each admission mode. Both modes passed 30 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 default build](docs/DEFAULT.md)** · 46 paired numeric exits match, including 31 rejections. [Signed SDK replay](research/mixed-bundle/)

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Signed SPV lifecycle in both ProtocolBundle modes](research/mixed-bundle/)** · Seven state transitions reproduced byte for byte on three local deployments. Bitcoin verification retains its pinned external code.

**Experimental research.** Five operation paths with a trusted Rust verifier, 25 client pairs and 21 signed state transitions. Do not use these artifacts to control funds.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 46/46 paired verdicts and numeric exits agree, including 31 rejections. The default build now uses these errors.

| Reference | Identity |
| --- | --- |
| Original project | [utxostack/ckb-bitcoin-spv-contracts](https://github.com/utxostack/ckb-bitcoin-spv-contracts) at [`94f5606bf3a80c201dc1bd341d739c32c1a29198`](https://github.com/utxostack/ckb-bitcoin-spv-contracts/tree/94f5606bf3a80c201dc1bd341d739c32c1a29198) |
| Original authors | Boyu Yang, KK11, EthanYuan, Chengxing Yuan and the SPV contributors · [Full upstream history](https://github.com/utxostack/ckb-bitcoin-spv-contracts/commits/94f5606bf3a80c201dc1bd341d739c32c1a29198) |
| Upstream license | MIT, copyright 2024 Boyu Yang |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[Client comparison](docs/CLIENT.md) · [Signed local chain](docs/SIGNED_NODE.md) · [Lifecycle Type](src/lifecycle.cell) · [Paired results](docs/LIFECYCLE.md) · [Dispatch study](docs/EQUIVALENCE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The [client](client/src/main.cell) implements group dispatch, initial layout, testnet reset and destruction. It invokes the full pinned Rust program for creation, updates and reorganization, including all Bitcoin proofs. The translated code dependency and signing identity change. The seven transitions on each arm include both mainnet Bitcoin headers and testnet3 genesis on an isolated CKB chain. Competing forks and live Bitcoin synchronization remain open.

The earlier two-operation program retains its separate 21 pairs. The initial dispatch projection has 12 isolated examples. Each corpus uses its own assumptions. See [header provenance and license](NOTICE.md).

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.76.0 --profile minimal --target riscv64imac-unknown-none-elf
./research/mixed-bundle/replay.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). The additional [client rows](docs/client.json), [lifecycle rows](docs/lifecycle.json) and saved [receipts](docs/signed.json) are also checked. Run `./scripts/node.sh` with the [node prerequisites](docs/SIGNED_NODE.md#reproduce) for a fresh signed trial. See [handover notes](docs/HANDOVER.md) before changing a pin.
