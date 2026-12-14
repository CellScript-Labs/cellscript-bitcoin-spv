# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/246a0694582619ed54f2f2d2f53d1fc730713fe9) uses Edition 2027, authoring v16.
46 paired numeric exits match, including 31 rejections. The client checks dispatch, reset and destruction. Creation, update and reorganisation retain the pinned Rust verifier. Seven signed transitions on each of three local deployments cover both Bitcoin data sets. The 21 lifecycle comparisons use a separate two-operation program.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [client](client.json) | Rust | 25 | 8 | 13,751,498 | 29,457 | 135,888 | 135,949 | 6,176 | 684,032 |
| [client](client.json) | CellScript | 25 | 8 | 13,181,480 | 30,234 | 6,504 | 6,565 | 3,232 | 16,384 |
| [lifecycle](lifecycle.json) | Rust | 21 | 7 | 4,852,365 | 16,635 | 135,888 | 135,949 | 3,152 | 679,936 |
| [lifecycle](lifecycle.json) | CellScript | 21 | 7 | 139,281 | 16,635 | 2,920 | 2,981 | 1,616 | 12,288 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Start with a full Git clone, the [project toolchain](../README.md#reproduce)
and Node 22.18 or newer with npm. From the repository root, run

```sh
./research/mixed-bundle/replay.sh
```

This includes the paired VM suite and [offline node replay](signed.json).
The [signed review](../research/mixed-bundle/) checks transaction bytes
through the generated Developer and Architect builders. The two modes
share the same [compiler revision](../compiler.rev) and use the
[pinned SDK](../research/mixed-bundle/sdk.rev).

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/tree/213a5f788133258b73ce1e15c7be669191260dae)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
