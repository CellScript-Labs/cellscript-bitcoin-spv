# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Bitcoin SPV Contracts is the work of Boyu Yang, KK11, EthanYuan, Chengxing Yuan and the SPV contributors. See [the reference tree](https://github.com/utxostack/ckb-bitcoin-spv-contracts/tree/94f5606bf3a80c201dc1bd341d739c32c1a29198) and the [author history](https://github.com/utxostack/ckb-bitcoin-spv-contracts/commits/94f5606bf3a80c201dc1bd341d739c32c1a29198). MIT, copyright 2024 Boyu Yang. A [verbatim license copy](licenses/upstream) is included.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The experiment does not redistribute the upstream contract source or binaries.

The [proof engine](verifier/proofs.rs) links the same pinned verifier library and includes the original project’s MIT-licensed error definitions from its local checkout. The original Rust contract delegates Bitcoin proof semantics to ckb-bitcoin-spv-verifier. Its C standard library remains a separate dependency. Three 80-byte header fixtures in [fixtures/headers](fixtures/headers) are verbatim from [ckb-cell/ckb-bitcoin-spv-testdata](https://github.com/ckb-cell/ckb-bitcoin-spv-testdata/tree/83704f0df0fce17ed8d65bac98514524d654f88a/main-chain/headers/continuous/case-0822528_0830592), files 0828576.bin through 0828578.bin, as pinned by the original project's tests/data submodule. Copyright 2024 Boyu Yang. See [the original WTFPL v2 license](licenses/bitcoin-testdata.txt). The MIT grant for new code does not change the license of those files.
