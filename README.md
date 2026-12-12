# Bitcoin SPV Contracts in CellScript

**Experimental research.** Destruction and testnet reset with 21 paired Type cases and 12 isolated dispatch cases. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [utxostack/ckb-bitcoin-spv-contracts](https://github.com/utxostack/ckb-bitcoin-spv-contracts) at [`94f5606bf3a80c201dc1bd341d739c32c1a29198`](https://github.com/utxostack/ckb-bitcoin-spv-contracts/tree/94f5606bf3a80c201dc1bd341d739c32c1a29198) |
| Original authors | Boyu Yang, KK11, EthanYuan, Chengxing Yuan and the SPV contributors · [Full upstream history](https://github.com/utxostack/ckb-bitcoin-spv-contracts/commits/94f5606bf3a80c201dc1bd341d739c32c1a29198) |
| Upstream license | MIT, copyright 2024 Boyu Yang |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Lifecycle Type](src/lifecycle.cell) · [Paired results](docs/LIFECYCLE.md) · [Dispatch study](docs/EQUIVALENCE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The lifecycle program checks actual Script arguments and group counts. It rejects operations outside destruction and testnet reset. Bootstrap, client rotation, Bitcoin header verification and chain reorganization are outstanding.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.76.0 --profile minimal --target riscv64imac-unknown-none-elf
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
