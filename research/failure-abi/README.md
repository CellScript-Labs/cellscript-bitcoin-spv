# 0.40 Failure ABI trial · Bitcoin SPV lifecycle and client

**46/46 verdicts and signed exit bytes match.** Of 31 rejected pairs, 11 matched the original exit on the control and 31 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

The partial lifecycle entry admits destruction and testnet reset. It identifies malformed create, update and reorganization inputs but refuses unsupported successful operations. The mixed client checks adjacency of absolute outputs before decoding group data. The client now reads group output data where the control read absolute output data. The upstream verifier still performs delegated checks.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/tree/318a4d3fba98e1a8e140977620b8522798065985). It retains the upstream reference `94f5606bf3a80c201dc1bd341d739c32c1a29198`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lifecycle | upstream | 7 | 14 | 1624425 | 3227940 | 135888 | 3152 | 679936 |
| lifecycle | control | 7 | 14 | 44463 | 90517 | 2520 | 2656 | 12288 |
| lifecycle | mapped | 7 | 14 | 45301 | 94624 | 2992 | 2784 | 12288 |
| client | upstream | 8 | 17 | 5761051 | 7990447 | 135888 | 6176 | 684032 |
| client | control | 8 | 17 | 5931722 | 7255451 | 6496 | 3216 | 16384 |
| client | mapped | 8 | 17 | 5926714 | 7254766 | 6504 | 3232 | 16384 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

Lifecycle adds 472 ELF bytes, 128 stack bytes and 838 accepted cycles in aggregate. The client adds 8 ELF bytes and 16 stack bytes while saving 5,008 accepted cycles. The selected cost comparison misses the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| lifecycle | 22 → 47 | 6 | 10 | 8 → 21 | Changed |
| client | 77 → 85 | 10 | 15 | 27 → 45 | Changed |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Signed node execution

Only the mixed client is deployed in this node trial. Mainnet headers and testnet genesis are fixtures on a local devnet. Twenty-five paired negative checks agree. Two additional missing bootstrap verifier checks fail with 5. The partial lifecycle entry has VM evidence only.

[signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
