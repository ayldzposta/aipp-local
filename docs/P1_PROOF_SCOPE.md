# P1 production proof scope

Six pinned Lean model audits and their selected Rust regression suites passed. The CTR forward-run theorem retains its historical propext dependency. Its premise is a sequence of Lean concrete steps. CPR simulation assumes Observed, and URO root completeness assumes inclusion. These are existing scoped models. Establish a separate relation from accepted Rust executions before carrying their conclusions into production claims. [Exact Lean and Rust output](../evidence/p1-proof-slice/model-and-tests.log)

The recommended first P2 slice uses verified MIR scalar calls and returns through PreparedMir::run_general. Define an independent transition relation over frame identity, instruction position, initialized slots, output and terminal outcome. Prove initialization, instruction and call/return correspondence on that slice. Inspect which executions use the separate scalar optimizations before claiming equivalence for the default CLI dispatch. [MIR dispatch](../src/mir.rs#L158) · [CTR](../formal/CTR.lean) · [CPR](../formal/CPR.lean)

Next extend the relation to normal cleanup, propagation, panic and double-panic abort in dependency order. The diagnostic trace calls the same general executor and recomputes metadata, while the prepared path can cache it. Construction equivalence and trace instrumentation need justification. Panic cases can allocate managed data, so a scalar-only relation cannot silently absorb the panic cases. The existing nested and double-panic fixtures both report RUN006 while recording different terminal outcomes. Preserve that distinction in the model. [Executor](../src/mir.rs#L209) · [Trace entry](../src/mir.rs#L342) · [Cleanup fixtures](../tests/ilc2972573.rs)

Root inclusion, allocator failure rollback, cleanup identity and conditional progress retain their separate proof obligations. [PO matrix](../requirements/PRODUCTION_PO_CLOSURE.md)

This is a proposed scope for review. P2 requires separate authorization and all production closures remain open.
