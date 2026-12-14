# Signed SPV state transitions

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/213a5f788133258b73ce1e15c7be669191260dae/docs/SIGNED_NODE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

[Recorded receipts](signed.json) · [driver](../node/src/main.rs) · [offline checks](../node/src/receipts.rs) · [client scope and costs](CLIENT.md)

An isolated CKB 0.207.0 integration chain at [f7fa443](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea) runs both arms with a disposable secp256k1 key. Bitcoin mainnet and testnet refer only to the supplied headers. All CKB transactions use the local chain.

Each arm has its own faucet-funded deployment with two 4,000 CKB budgets. The original arm deploys the Rust Type. The mixed arm deploys the CellScript parent and the Rust program. Each bootstrap creates four 1,000 CKB typed outputs. WitnessArgs contains the bootstrap or update in output_type and the signature in lock. The same owner signs all inputs in each transition. The group identifier is derived separately from each budget input. Reset and destruction omit the verifier dependency.

The driver requires a successful dry run, checks the serialized committed body including witnesses, reads every new live Cell and checks that the inputs are spent. Two deployments and fourteen signed transactions committed. The following whole-transaction dry-run cycles include the signing Lock. New keys and outpoints can change these costs.

| Header set | Operation | Original | Translated |
| --- | --- | ---: | ---: |
| 828576 | Bootstrap | 2,465,776 | 2,539,694 |
| 828577 | Update | 2,440,725 | 2,557,366 |
| 828578 | Reorganization branch with shared prefix | 3,254,998 | 3,356,210 |
| 828578 | Destroy | 1,870,845 | 1,703,087 |
| Testnet3 genesis | Bootstrap | 2,458,403 | 2,549,756 |
| Testnet3 genesis | Reset | 2,003,406 | 1,719,978 |
| Testnet3 genesis | Destroy | 1,905,292 | 1,728,173 |

The 52 negative dry runs comprise 14 missing signatures, 20 creation errors across the four groups, two absent translated verifiers, four partial destructions, two disallowed resets, six update failures and four reorganization failures. For Type controls the driver signs the changed transaction. Each rejection is matched to its expected group, Script hash and code. The modified header in the update returns 106. This observes a rejected proof and does not isolate the order of individual Bitcoin checks.

## Reproduce

Follow [the prerequisites](../README.md). Use `./scripts/check.sh` to rebuild both programs, replay the VM comparisons and verify the archived receipts. The code bytes omitted from the two deployment records are reconstructed from the pinned builds. Tests recompute body hashes, verify the input links, dependencies, state, exact proof fields and recovered signer, and reject seven altered records. Offline checks cannot independently establish chain inclusion or recompute a node's observed dry-run cycles.

For a fresh trial, install the CKB build prerequisites including Rust 1.95.0, CMake, Clang and system development tools. Run `./scripts/node.sh`. An absolute `CKB_BIN` may point to a prebuilt binary from [the pinned source](../node/ckb.rev). The driver checks its version and records the binary SHA-256. The script prints the local evidence directory and runs a separate check on the new receipts. Public CI runs the saved checks and VM comparisons. A new chain is a local integration step.

The trial covers the selected states and the declared external verifier. [Developer and Architect admission](../research/mixed-bundle/) now cover the separate mapped deployments. Independent native Bitcoin proof verification, RGB++ composition and production migration remain open.
