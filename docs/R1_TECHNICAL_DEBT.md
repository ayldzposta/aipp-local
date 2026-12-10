# v0.1.10 — R1 Technical Debt Closure (partial)
Basis: REQ v1.0.0-rc.1 TYP-003, EXE-001, MEM-003, CTS-001–004; user-provided v0.1.9 evidence archived in evidence-v0.1.9. Prior evidence is not current-version evidence.

Implemented in source, NOT-RUN: corrected stale Float32 test; atomic compare_exchange_weak loop retains Rust 1.75 compatibility and non-recycled IDs; scalar nonrecursive function lowering by bounded inlining, isolated lexical scopes, return slots and CFG joins; direct scalar generic parameters select a concrete HIR specialization; arithmetic source spans and CLI diagnostics; exact paired stderr comparison for negative differential fixtures. Four new Rust test functions and four new differential cases. No new dependencies.

Limitations: no recursive MIR calls, separate executable function bodies, generic aggregates, general specialized call rewriting, GC root stack, resource handles, full cleanup, namespace isolation or Decimal128 implementation. No full source mapping for all diagnostics. Inlining is an engineering choice, not a final ABI. Limits and unsupported constructs fail closed. Full R1 conformance and independent approval remain blocked. No REQ scope change.

B01/B02: prior version passed; current version requires rerun. B03/B06/B07/B12: partial. B04/B05/B11/B14: open. B08/B09/B10/B13: partial. BUG-001 carried forward; BUG-002 and WARN-001 remediation pending verification.
