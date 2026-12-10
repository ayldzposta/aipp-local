# v0.1.27.10 — Unified managed payload candidate

Based on v0.1.27.9. HashMap remains default, arena-backend remains opt-in. Fixed GC remains default. Both backends now expose GraphHeap<T>, with Heap as the compatible unit-payload alias. Object owns payload and edges; sweep drops both together. AST list storage and MIR payload maps are removed. MIR singleton list literals store their Value inline; all list consumers use a shared slice view. Prospective edges are still pinned during pressure collection. Inline object size and dynamic payload charge are counted separately. This is logical accounting, not RSS or allocator capacity accounting.

Status: implementation candidate, not compiled or benchmarked here. Existing integration test files unchanged; internal pressure test updated to typed heap. Six new tests, expected 270 total. No new dependencies or unsafe blocks.

| ID | Status |
|---|---|
| PAYLOAD2710-01/02/03 | Implemented, unverified |
| PAYLOAD2710-04 | Open: handle representation unchanged |
| PAYLOAD2710-05 | Partial: component profiling, no causal attribution |
| PAYLOAD2710-06 | Partial: singleton allocation fast path, no dispatch rewrite |
| PAYLOAD2710-07 | Partial: singleton backing allocation avoided |
| PAYLOAD2710-08 | Partial: live logical accounting, not reserved capacity or alias-exact |
| PAYLOAD2710-09 | Partial: existing arena buffer reuse retained |
| PAYLOAD2710-10/11 | Partial: existing and new tests pending |
| PAYLOAD2710-12 | Partial: control build only, no machine-code audit |
| PAYLOAD2710-13 | Partial: direct backend benchmark, CLI randomized pairs, in-process randomized blocks |
| PAYLOAD2710-14/15 | Pending local measurements and MSRV tests |

No technical debt CLOSED. Performance not established. R1 approval blocked. Run bash verify-local2710.sh. Valid JSON is retained even when latency gate returns nonzero. P99 mixed check is additional proposed criterion, separate from existing median/P95 gate. No claim of complete memory safety.
