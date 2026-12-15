# P1 TYP-001 and TYP-002 static type oracles

Ten candidate sources distinguish nominal record names, Bool conditions, mutable bindings, default Unit returns, and Optional type context. Each positive control has a paired rejection case. The interpreter and MIR agree on exact output, status, diagnostics and spans across twenty observations.

These cases cover selected nominal and inference rules. Full generic invariance and recursive signature constraints require separate evidence. The observations supplement FR-002, FR-003, FR-004 and FR-012 review without changing gate bindings.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-static-type-oracles/replay.py target/debug/aiplus`.
