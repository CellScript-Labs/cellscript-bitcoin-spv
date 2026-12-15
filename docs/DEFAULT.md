# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d) uses Edition 2027, authoring v17.
The 46 client and lifecycle pairs include 31 rejections. The update Lock adds 18 pairs with matching exits and transaction sizes. The client checks dispatch, reset and destruction. Creation, update and reorganisation retain the pinned Rust verifier. Seven signed transitions on each of three local deployments cover both Bitcoin data sets. The 21 lifecycle comparisons use a separate two-operation program.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [client](client.json) | upstream | 25 | 8 | 13,751,498 | 29,457 | 135,888 | 135,949 | 6,176 | 684,032 |
| [client](client.json) | cellscript | 25 | 8 | 13,091,610 | 30,234 | 6,184 | 6,245 | 3,232 | 16,384 |
| [lifecycle](lifecycle.json) | upstream | 21 | 7 | 4,852,365 | 16,635 | 135,888 | 135,949 | 3,152 | 679,936 |
| [lifecycle](lifecycle.json) | cellscript | 21 | 7 | 126,342 | 16,635 | 2,576 | 2,637 | 1,616 | 12,288 |
| [update-lock](update-lock.json) | upstream | 18 | 5 | 2,577,478 | 13,512 | 47,200 | 47,261 | 2,800 | 593,920 |
| [update-lock](update-lock.json) | cellscript | 18 | 5 | 394,784 | 13,512 | 13,720 | 13,781 | 2,640 | 24,576 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Follow the [project reproduction steps](../README.md#reproduce). The [current signed run](signed.json) binds the client, with separate [Lock fixtures](../tests/support/update_lock.rs). Archived SDK experiments retain their own revisions.

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-bitcoin-spv/tree/213a5f788133258b73ce1e15c7be669191260dae)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
