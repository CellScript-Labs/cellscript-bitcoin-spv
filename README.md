# Bitcoin SPV Contracts in CellScript

The [CellScript client](client/src/main.cell) implements all five SPV state transitions. The [pinned proof engine](verifier/proofs.rs) handles Bitcoin bootstrap and header proofs. The [update Lock](src/update_lock.cell) is a separate entry.

* [Client results](docs/PROOFS.md) cover 66 matching exits, including 54 rejections. Three local runs confirmed 21 transactions per implementation and recorded 156 rejection checks in total.
* [Signed SDK replay](research/mixed-bundle/) reconstructs the 21 translated transactions in both admission modes.
* [Other measurements](docs/DEFAULT.md) include 18 isolated Lock comparisons and the earlier two-operation lifecycle study.

This is experimental software. The fixtures do not establish production equivalence.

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

[Recorded witness layouts](docs/witness.json) · [Receipts](docs/signed.json) · [Signed costs](docs/signed-costs.json) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The [client](client/src/main.cell) checks the Type ID, info and client positions, client rotation, fork and tip identities and chain work. The translated deployment has a new Script identity. Reset and destruction run without the proof dependency. The signed fixtures use Bitcoin mainnet headers and testnet3 genesis on local CKB chains. They cover a longer extension of the same prefix. Competing forks and live synchronization remain open.

The earlier two-operation program retains its separate 21 pairs. The initial dispatch projection has 12 isolated examples. Each corpus uses its own assumptions. See [header provenance and license](NOTICE.md).

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.76.0 --profile minimal --target riscv64imac-unknown-none-elf
./research/mixed-bundle/replay.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). The [client rows](docs/client.json), [state cases](docs/state.json), [profiles](docs/profiles.json), [lifecycle rows](docs/lifecycle.json) and saved [receipts](docs/signed.json) are also checked. Run `./scripts/node.sh` with the [node prerequisites](docs/SIGNED_NODE.md#reproduce) for a fresh signed trial. See [handover notes](docs/HANDOVER.md) before changing a pin.
