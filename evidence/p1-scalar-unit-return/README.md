# Nested Unit return observation for P2 scope review

The narrow P2 decision draft calls for normal returns with and without a value. This candidate witness uses a Unit function with an explicit return on one Bool branch and an implicit return on the other. A Unit relay calls it and prints a marker after returning. The main function calls the relay for both Bool values. [Scope decision draft](../../docs/P2_NARROW_SCOPE_DECISION.md)

Both CLI modes exited 0 with exact output `11\n33\n22\n33\n44\n` and empty stderr. The prepared dispatcher, explicit general path and diagnostic trace produced the same bytes. The trace shows four calls with no destination and four resumptions at the saved caller instruction. It records zero return-value transfers and a final Finished row. The existing control trace auditor accepted the trace. The observation supports the proposed Unit boundary. A production transition proof for every admitted program remains open.

The initial probe compilation failed because `Term` does not implement `PartialEq`. Matching the public enum variant fixed the probe. The corrected replay and 15 existing CTR/CPR Rust tests passed. The recorded Full Gate was revalidated for `ea50ca4`, and the independent review batch preflight remains blocked at exit 2 with zero signatures. [Commands and outcomes](verification.log)

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-scalar-unit-return/replay.py`.
