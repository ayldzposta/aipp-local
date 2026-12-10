# v0.1.11 — Remaining Technical Debt & Final Conformance (increment)

Baseline: v0.1.10, user evidence 92 regression tests and 38 gate records PASS, archived under evidence-v0.1.10-template. No inherited PASS applies to this version.

## Implementation
- MIR Invoke instruction with explicit destination, entry block, argument-to-parameter mapping and source span. ReturnValue terminator. Each call allocates a fresh slot frame; caller frame remains intact. Shared fuel and maximum depth 64. The interpreter uses bounded Rust recursion, not an iterative VM stack.
- Callable bodies emitted once per function and concrete scalar argument signature; registration precedes lowering so direct and mutual recursion resolve. Scalar generic bodies use existing typed HIR specializations. No aggregate specialization or native ABI.
- Verifier checks callable target, parameter types and uniqueness, consistent signatures, disjoint reachable CFGs, initialized parameter/operand slots and return types. Unreachable blocks retain structural checks only.
- Regression: replace obsolete recursion rejection with depth-limit check; add factorial, mutual recursion, invalid call target and invalid return type. Expected 96 tests, 17 differential scenarios (34 executions), 42 gate records when fresh build succeeds.
- Gate fingerprints now include RTM CSVs and verify.sh. Existing 14 source fixtures unchanged.

## Remaining blockers
B03/B07 partial scalar specialization; B04/B05 generic aggregates open; B06 scalar calls/recursion implemented, not verified, non-scalar calls open; B08 GC temporary roots open; B09 cleanup partial; B10 module isolation partial; B11 Decimal128 open (no scope change); B12 diagnostic and execution equivalence partial; B13 atomic evidence incomplete; B14 independent approval open. Rust 1.75 not verified. No claim of full R1 compliance. The requirement baseline is not changed.

## Validation
Python structural checks and shell syntax checked. Rust/Cargo unavailable in author environment; all new Rust behavior NOT-RUN. Run bash verify.sh locally. Gate intentionally remains APPROVAL BLOCKED. No production approval.
