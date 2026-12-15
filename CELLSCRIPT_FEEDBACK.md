# CellScript feedback · Bitcoin SPV Contracts

## Default build at [ff66ab05](compiler.rev)

The [paired client](docs/PROOFS.md) preserves 66 numeric exits and witness digests. Named errors, source views and fixed wire sizes cover the state machine. The [proof adapter](verifier/proofs.rs) removes repeated full Type validation. Account for both code Cells and for the extra dependency on proof paths. The [SDK replay](research/mixed-bundle/) checks raw empty slots in both modes. Earlier findings below describe their respective compiler pins.

## Authoring v16 · Migration evidence

All 3 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Proof and wallet placement · High · Verified boundary

Run [the two-mode replay](research/mixed-bundle/) at `c4a998a86`. The wallet and Type retain the same table at slot 0, including the output-type payload in the applicable operations. The creation entry binds output 0. Later steps bind input 0. Reset and destruction operate without the external verifier dependency. Both modes reject 19 stale commitments per run. Derive placement from the exact current group, including a group with only outputs.

Both saved deployments and the independent local rerun preserve the authorization bytes. Binding a physical position and preserving the old proof leave foreign verification with the actual deployed programs. Keep #144 and #145 scoped to explicit placement and coverage.

## CLI digest deprecation · Low · Reproduced on the public dependency

The receipt build in `research/mixed-bundle/verify.sh` with the pinned public tool dependency `1f465296` emits a deprecation warning at `src/cli/commands.rs:1402` for `GenericArray::as_slice`. Both builds and receipt checks succeed. Use a slice reference directly when updating this CLI check and retain the existing digest test.

## Evidence boundary · High · Open

Run ./scripts/check.sh and examine [21 pairs](docs/lifecycle.json). Eight strict ProofPlan records pass for the subset. The [additional 25 client pairs](docs/CLIENT.md) and [signed trial](docs/SIGNED_NODE.md) cover five paths with a trusted upstream verifier. Both assurance modes now cover the separate mapped deployments. Independent native bootstrap and update semantics remain open. See [lifecycle limits](docs/LIFECYCLE.md).

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/lifecycle.json) for the [translated entry](src/lifecycle.cell). For example, `destroy-missing-client` returns 47 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 21 verdicts agree, but 14 of 14 rejections have different numbers. The translated dispatch and validation guards share the same failure exit. These rows include unsupported modes with deliberately incomplete inputs.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 5 | `destroy-missing-client` | 47 | 5 |
| 6 | `destroy-extra-client` | 47 | 5 |
| 7 | `destroy-max-count-short` | 47 | 5 |
| 11 | `reset-mainnet` | 16 | 5 |
| 12 | `reset-signet` | 16 | 5 |
| 13 | `reset-signet-high` | 16 | 5 |
| 14 | `reset-other` | 16 | 5 |
| 15 | `reset-excess` | 16 | 5 |
| 16 | `reset-unequal` | 16 | 5 |
| 17 | `args-short` | 4 | 5 |
| 18 | `args-long` | 4 | 5 |
| 19 | `create-count-only` | 32 | 5 |
| 20 | `update-empty-data` | 48 | 5 |
| 21 | `reorg-empty-data` | 65 | 5 |

## Dynamic EXEC position · Medium · Fixed locally, open at public pin

On `1f465296` run `./scripts/check.sh` and inspect `target/artifacts/client.elf.meta.json`. Search for `exec-process-replacement`. The detail names `CellDep#0` and the access lists a numeric zero alongside `provenance.index.kind = dynamic` and binding `position`. The [client](client/src/main.cell) searches for the verifier by hash. In [the comparison](tests/support/client.rs) the verifier is at index 1 on bootstrap and index 2 on the normal update. Index 0 holds the parent. A static zero misstates what is executed. Preserve the binding in every consumer and reject conflicting representations.

Recompiling this package against the local development tree of `5ee88b677` with only `vm-runner` produced schema 80, `CellDep#$position` and a single `provenance.index` selector. The independent checker passed. All 28 runtime access records had selector provenance, strict issues remained zero, the effect summary matched and the 6,496-byte ELF was identical to the public build. Runtime proof records moved from 24 to 27 across these compiler revisions. The original version remains pinned for public reproduction.

## Historical mixed client costs and exits

With compiler `1f465296` run `./scripts/check.sh` and compare [the 25 pairs](docs/client.json). Interleaved, BadTip, BadWidth, BadClientId, MainnetReset and Partial all return 5 in CellScript. The reference codes in that order are 33, 37, 39, 40, 16 and 47. The eleven other rejections preserve the external verifier codes. Preserve both error origins in generic tooling.

Bootstrap, update and reorganization require a second executable and add 106,951, 116,630 and 118,161 cycles in the three [example rows](docs/CLIENT.md). The deployment retains the full Rust program. Some work repeats because the external code rechecks the parent predicates. This integration cost is measured on one compiler. It does not demonstrate a compiler regression. Investigate narrower generic proof adapters and report costs by generation before attributing overhead to lowering.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 14 application transactions and 38 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/mainnet_headers/destroyed/tx/witnesses/1` in [the signed receipt](docs/signed.json). Expect the builder to preserve the raw zero-byte slot. The client transaction uses several zero-byte slots. Preserve their exact positions beside the standard table, including trailing empty slots.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 4 of 14 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 14 standard tables, 24 raw empty slots and 0 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 20 of 31 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 46 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Compare a partial destruction (47), reset outside testnet (16) and incorrect initial tip (37). Preserve adjacency before data validation. Checking the first error in arbitrary combinations still needs additional upstream vectors.

**Performance and maintenance.** Lifecycle adds 472 ELF bytes, 128 stack bytes and 838 accepted cycles in aggregate. The client adds 8 ELF bytes and 16 stack bytes while saving 5,008 accepted cycles. The strict no-increase target remains open. Measure each new precondition separately before claiming zero overhead. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

## 0.40 signed replay · b52e7e278 · Verified scope

Run the [signed study](research/mixed-bundle/) with the pinned compiler and SDK. Twenty-one signed state transitions from three deployments reproduce byte for byte. Both modes reject all 19 stale commitments per deployment. Bitcoin proof validation remains in the original verifier. This result covers completed transactions. It leaves automatic signing and untested compositions open.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.
