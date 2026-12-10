# v0.1.14 — Managed MIR subset & Resource Lifecycle

Baseline: 58/58 source hashes match user v0.1.13 report. Existing requirements unchanged.

Implemented (Rust execution pending): typed List construction/index, Optional construction and lazy coalescing, Result construction and transfer, recursive generic parameter matching using typed HIR, managed heap payloads and conservative roots across VM frames, host FileHandle with shared idempotent close, two Decimal boundary tests. No AST fallback. The file API is host-only and not a sandbox API. All slots remain roots until frame exit or overwrite; no precise liveness or byte budget. Invalid optional unwrap fails closed; verifier does not prove variant dominance. No nominal struct/enum MIR, Result propagation, MIR defer/unwind, qualified module types/constructors or complete specialization rewriting. No change to R1 approval. Rust 1.75 and full regression not executed in packaging environment.

New regression: 8 managed MIR, 1 host resource, 2 Decimal = 11 (135 total planned). Six differential pairs (54 executions total, 62 top-level checks planned). Existing 14 source fixtures retained. New atomic evidence mapping is supplemental, not a change to approved requirements.
