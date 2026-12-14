# Maintaining Bitcoin SPV Contracts

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/blob/213a5f788133258b73ce1e15c7be669191260dae/docs/HANDOVER.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/utxostack/ckb-bitcoin-spv-contracts/blob/94f5606bf3a80c201dc1bd341d739c32c1a29198/contracts/ckb-bitcoin-spv-type-lock/src/entry.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Replay the client

Run [the isolated node trial](SIGNED_NODE.md#reproduce). Preserve the node revision, binary SHA-256, three header fixtures, verifier identity, expected receipts and exact chain assumptions. Check the recorded block status and regenerate the deterministic [Type measurements](CLIENT.md) separately. A change to the upstream binary requires reviewing the verifier declaration, both literal hashes in the client, the package lock, driver pin and transaction dependencies together. An upstream migration changes the reference arm, the delegated code and possibly the new parent identity.

## Composition to validate

Bind the info and client Cells by exact positions and identities. Use the new state as a dependency only after it is committed. A consuming protocol must identify which chain and proof the selected output authenticates.

[The two-mode replay](../research/mixed-bundle/) binds the selected signed transactions on two deployments. A direct pairing between the translated SPV client and the RGB++ time Lock still requires a separate identity and proof review.
