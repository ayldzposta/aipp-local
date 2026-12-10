# v0.1.25 — partial precise GC development candidate

Baseline: v0.1.24, 72 verified source hashes matched archive and working tree. All existing test files preserved byte-for-byte. Rust 1.75 target, no dependencies or language/API additions. R1 approval BLOCKED.

Actual baseline inspection: v0.1.24 scans all frame roots before each instruction/terminator; collection itself occurs on allocation pressure. The earlier description of collection on every instruction was inaccurate. v0.1.25 skips root scanning at nonallocating steps except periodic safepoints. Normal CFG backward liveness uses bounded fixed point and instruction suffix transfer on demand. Dead current-frame slots are cleared at safepoints, suspended callers remain conservative. Any cleanup or file operation disables precision for the whole program; analysis budget exhaustion also falls back. Allocation pressure collection remains, prospective payload edges protected. Periodic sweep every 256 steps only when precision enabled. No performance measurement yet; repeated suffix scans can cost more for large blocks. AST list accounting includes nested owned strings, boxes, records and enums; excludes allocator metadata, resource internals, transient allocations and non-list values. 64 MiB logical heap budget inherited, not RSS limit.

| ID | Implementation status (no CLOSED claims) |
|---|---|
| DEV25-01 | Partial: normal CFG fixed point, bounded fallback |
| DEV25-02 | Partial: on-demand instruction liveness, no stored maps |
| DEV25-03 | Partial: current frame only; suspended frames conservative |
| DEV25-04 | Open: conservative fallback for cleanup programs |
| DEV25-05 | Partial: allocation pressure retained; periodic sweep; skip unnecessary scans |
| DEV25-06 | Partial: nested AST list payload accounting |
| DEV25-07 | Open: lifecycle dataflow |
| DEV25-08 | Open: alias state verification |
| DEV25-09 | Open: existing cleanup verifier unchanged |
| DEV25-10 | Open: existing panic tests preserved |
| DEV25-11 | Open: existing Result cleanup tests preserved |
| DEV25-12 | Open: concurrent filesystem stress/security |
| DEV25-13 | Partial: existing exhaustion tests preserved, new loop pressure cases |
| DEV25-14 | Open: no benchmark run |
| DEV25-15 | Partial: five new tests, one differential pair and one supplementary evidence row |
| DEV25-16 | Partial: baseline hashes and test preservation checked; Rust build not run |

Known limitations: no precise exceptional-edge analysis, no complete frame or resource accounting, no new malformed CFG tests, no concurrent filesystem hardening, no full monomorphization or full atomic conformance. All new executable tests NOT-RUN until real toolchain evidence. Existing file and cleanup programs use conservative roots. No performance improvement claim without benchmark. Full AST/MIR equivalence remains unproven.
