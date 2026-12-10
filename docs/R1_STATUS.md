# R1 completion status — 0.1.1
Basis: REQ v1.0.0-rc.1 §9.10 TYP-004, §9.11 ERR-001–003, §50 CTS-001–004, §51. Source: compiler 0.1.0 and original conformance 0.9.4.
- Added contextual Some(T), Ok(T), Err(E) and Result propagation; five new Rust tests, NOT-RUN. Internal diagnostic sentinel carries early return, not a user diagnostic. Cleanup saves pending propagation across calls; full panic/cleanup semantics remain unverified.
- Added baseline 14 source fixtures and runner with timeout, diagnostic category and exit checks. Exact diagnostic codes and semantic output oracles are not specified for these original fixtures; PASS is source acceptance only.
- RTM structural validator: 10/10 checks passed; 479 proposed scenarios are NOT-RUN. No product evidence.
- Open: generics, tracing GC, Byte/Float/Decimal runtime, namespace resolution, full optional/Result semantics, cleanup on fuel exhaustion/double panic, full atomic oracle approval, baseline approval and Decimal scope conflict. No sandbox. No R1 approval.
- Decisions: Some spelling and contextual-only constructors, internal sentinel, Python runner and 10s timeout are experimental. No new dependencies.

## 0.1.2 update
Float64 subset and standalone heap prototype added; see MEMORY_MODEL.md. All Rust tests remain NOT-RUN. MEM-001/002 not satisfied; R1 approval blocked.

## 0.1.3 update
Managed list handles and restricted main-block collection integrated in source. MEM-001/002 partial; general safepoints, global/FFI roots, generics, Byte/Float32/Decimal, namespace resolution, cleanup limits and baseline approval remain open. Rust compilation and tests NOT-RUN.


## v0.1.5
Static specialization planning and canonical module graph discovery added. See docs/SPECIALIZATION_MODULES.md. Rust compilation and tests NOT-RUN. R1 approval BLOCKED.

`aiplus specializations examples/generic.aipp`

`aiplus modules examples/modules/main.aipp`
