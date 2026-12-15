# P1 RSS-13 MIR verifier cardinality boundaries

The probe constructs six MIR plans through the public Rust types and calls both verify and PreparedMir::new. Each pair varies one cardinality. The slot pair uses one return block and unused Int slots. The block pair uses a reachable jump chain and no slots. The instruction pair uses repeated valid constant writes in one block with one slot. This isolates each check from the initialization matrix limit.

| Dimension | Accepted | Receives MIR002 |
| --- | ---: | ---: |
| Slots | 4,096 | 4,097 |
| Blocks | 1,024 | 1,025 |
| Instructions | 65,536 | 65,537 |

All twelve verifier and preparation observations agree. The 18 tests in the MIR integration target also passed. These are direct verifier and preparation limits. Source lowering has separate boundaries, and the probe does not execute the generated plans or measure a process memory ceiling. NFR-019 and RSS-13 gate mapping remains pending.

Replay from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-rss13-mir-cardinality/replay.py` and `RUSTUP_TOOLCHAIN=1.75.0 cargo test --locked --offline --test mir`.
