# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Bitcoin SPV Contracts is the work of Boyu Yang, KK11, EthanYuan, Chengxing Yuan and the SPV contributors. See [the reference tree](https://github.com/utxostack/ckb-bitcoin-spv-contracts/tree/94f5606bf3a80c201dc1bd341d739c32c1a29198) and the [author history](https://github.com/utxostack/ckb-bitcoin-spv-contracts/commits/94f5606bf3a80c201dc1bd341d739c32c1a29198). MIT, copyright 2024 Boyu Yang. A [verbatim license copy](licenses/upstream) is included.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The experiment does not redistribute the upstream contract source or binaries.

The original Rust contract delegates Bitcoin proof semantics to ckb-bitcoin-spv-verifier. Its pinned C standard library and test-data submodules remain separate.
