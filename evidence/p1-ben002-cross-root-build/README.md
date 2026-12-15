# P1 BEN-002 cross-root build reproducibility

Four clean release builds used Rust and Cargo 1.75.0, the same 31 verified package inputs, locked offline resolution, and separately allocated Cargo target directories. The source roots have different names and lengths. Each executable passed its version query.

| Build pair | Comparison |
| --- | --- |
| Default flags | Different SHA-256 digests and sizes: 5,476,792 and 5,476,816 bytes |
| Common source-path remaps | Byte-identical by SHA-256, 5,476,824 bytes each |

The exact commands, path remaps and output digests are in the [verification log](verification.log). This expands the previous [same-root evidence](../../docs/P1_MEASUREMENT_SCOPE.md) to two distinct roots on one Linux x86_64 host. Cargo offline mode controls dependency resolution. OS-level network access and provider isolation were not observed in this run. The remap options were local to the subprocesses. No release configuration or protected worktree source was changed.

The result supports prospective BEN-002 and ADR-004 review. AIR-035 and NFR-009 remain future-scope candidates in the recorded R1 inventory. A reviewed build recipe and applicability decision still precede gate registration.

Replay from the P1 checkout using `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-ben002-cross-root-build/replay.py`.
