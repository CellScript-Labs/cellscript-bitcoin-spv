# CellScript feedback · Bitcoin SPV Contracts

## Evidence boundary · High · Open

Run ./scripts/check.sh and examine [21 pairs](docs/lifecycle.json). Eight strict ProofPlan records pass for the subset. Missing evidence includes full bootstrap and update semantics, both assurance modes and a signed node replay. See [lifecycle limits](docs/LIFECYCLE.md).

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
