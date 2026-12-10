# DEV26 implementation matrix
Conditional baseline: v0.1.25, 73 source hashes verified against supplied report. MSRV evidence pending. No requirement CLOSED.

| ID | Status | Evidence / limitation |
|---|---|---|
| DEV26-01 | OPEN | Cleanup programs retain conservative roots |
| DEV26-02 | PARTIAL | Precomputed sorted slot maps, bounded entries, conservative fallback |
| DEV26-03 | OPEN | Suspended frames conservative |
| DEV26-04 | OPEN | Existing shared state retained |
| DEV26-05 | OPEN | Alias tests only, no static dataflow |
| DEV26-06 | PARTIAL | Logical File state charge per MIR payload; possible alias overcount; no kernel/allocator accounting |
| DEV26-07 | PARTIAL | Existing verifier exercised by new negative tests; no new verifier algorithm |
| DEV26-08 | OPEN | No new exceptional CFG analysis |
| DEV26-09 | OPEN | Existing unwinding retained |
| DEV26-10 | OPEN | Existing Result cleanup retained |
| DEV26-11 | OPEN | No concurrent filesystem tests |
| DEV26-12 | PARTIAL | Quota reuse regression test |
| DEV26-13 | OPEN | No benchmark; map construction may increase startup memory/time |
| DEV26-14 | PARTIAL | Two malformed MIR tests |
| DEV26-15 | PARTIAL | One differential pair and supplementary case |
| DEV26-16 | PARTIAL | Baseline hashes verified; Rust unavailable locally |

All new tests NOT-RUN until real execution. Root maps use a two-million-entry logical budget, not a process memory limit. Existing fallback for cleanup and file operations unchanged. R1 APPROVAL BLOCKED.
