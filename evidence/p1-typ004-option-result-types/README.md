# P1 TYP-004 Optional and Result typing boundary

Five source fixtures produce ten paired observations. Explicitly typed Optional and Result controls execute successfully. Assignments from Result to Optional and from Optional to Result fail with SEM003 at the attempted conversion site. Coalescing an Int Optional with a Bool right operand fails in semantic analysis even when the left operand is Some.

These cases supplement the [coalescing and propagation controls](../p1-option-result-oracles/README.md) with exact type rejection evidence. They do not establish every nested Optional and Result type rule. The approved gate mapping remains pending.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ004-option-result-types/replay.py target/debug/aiplus`.
