# SPV Type groups with existing transaction signatures

## 0.40 signed replay

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) replaces [the earlier study pin](https://github.com/CellScript-Labs/CellScript/commit/c4a998a866828cec0de1178e6cda8c3317b345a0) for this replay. Twenty-one signed state transitions reproduce byte for byte. The [third deployment](current.json) uses a new local chain and fresh signatures. Its [seven projections](current-review.json) include a reorganisation and a testnet reset. Both modes reject all 19 stale commitments per deployment. Bitcoin proof validation remains in the original verifier. The signed archive and the original translation pin stay fixed. The signed-admission CI job fetches the two pinned dependencies and runs the full replay.

## Scope

Both ProtocolBundle modes reproduced seven signed state transitions from the [first deployment](../failure-abi/signed.json) and again from a [fresh local deployment](repeat.json) on CKB 0.207.0. Each round uses its own keys, OutPoints and signatures. Compare the [first materialization](evidence.json) with the [repeat](repeat-review.json). Developer compiles the source. Architect validates the ELF and sidecars independently. Each uses its own builder and checks the executable against the deployment.

| Vector | Stage | First Type member | Witness bytes in order | Transaction bytes |
| --- | --- | --- | --- | ---: |
| Mainnet headers | Create | Output 0 | 173 | 1,528 |
| Mainnet headers | Update | Input 0 | 261 / 0 | 1,087 |
| Mainnet headers | Reorganize | Input 0 | 341 / 0 / 0 | 1,528 |
| Mainnet headers | Destroy | Input 0 | 85 / 0 / 0 / 0 | 544 |
| Testnet genesis | Create | Output 0 | 173 | 1,528 |
| Testnet genesis | Reset | Input 0 | 85 / 0 / 0 / 0 | 1,559 |
| Testnet genesis | Destroy | Input 0 | 85 / 0 / 0 / 0 | 544 |

These Bitcoin data sets run on local CKB. Their names describe the input vectors. The [harness](src/main.rs) resolves previous outputs and all Type members. Creation has no Type input. Destruction has no Type output. The first table carries the wallet signature with the original output-type payload where applicable. The wallet covers this record and the remaining same-group slots. The CellScript action consumes zero generated argument bytes. No CSARG is inserted into the table.

The 45 ProofPlan records and ten inferred context reads cover the selected action. The [trusted upstream program](../../client/Cell.toml) still handles creation, update and reorganization. The reset and destruction fixtures omit its dependency. Preserve those differences when resolving deployment inputs.

### What the results mean

Both modes preserved every signed byte. Each rejected 19 stale slot commitments per deployment and rejected each Recipe when its entry was bound to another code hash. Both strict checks pass at the [development pin](compiler.rev). The [SDK test](check.mjs) checks the zero-argument encoder and physical location of the program. The application freezes each original witness as a whole. An encoding label gives a packer no authority to alter signatures.

[Offline receipt checks](../../node/src/receipts.rs) reconstruct the transactions, check deployment identities and signatures, and validate the recorded outcomes. Fresh local execution independently exercises the node and its rejection controls. The assurance report alone cannot attest block inclusion, foreign consensus or the behavior of a trusted child. These data do not establish an end-to-end pairing between the translated SPV and RGB++ clients.

### Reproduce

Use the [project prerequisites](../../README.md), Node 22.18 or later and a full clone including the [baseline](../failure-abi/baseline.rev). Supply Git checkouts containing the [compiler](compiler.rev) and [SDK](sdk.rev).

```bash
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
CKB_BIN=/path/to/ckb research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust --live
```

The first command regenerates all three sets of archival projections, checks them against the saved results and verifies the receipts. The second also starts a local integration chain with the [pinned node revision](../../node/ckb.rev), verifies its new receipts and reconstructs their signed bytes in both modes. Fresh keys and costs vary. Public CI rebuilds the three deployments and also runs the public reference tests.
