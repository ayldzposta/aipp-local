# v0.1.16 — partial deterministic cleanup and layout verification

Baseline: v0.1.15, 140 regression tests, 72 gate rows. All 63 baseline hashes matched the uploaded report before changes.

Implemented: lexical defer registration at lowering time, LIFO cleanup expansion on normal scope exit, return and Result propagation. Captures retain slot identity; return values are copied before cleanup. Function lowering isolates cleanup state. This is static CFG expansion, not a dynamic VM cleanup stack. Runtime errors still exit directly; panic and double-panic unwinding are NOT implemented. Do not use MIR defer for critical resources yet.

Nominal layout metadata is emitted from semantic analysis and verified for record field count, names, types, enum variant and payload types, and field access. This checks consistency against embedded metadata, not authenticity of externally supplied MIR or native ABI layout. Existing layout gathering is extended to non-generic nominal types.

Seven new differential cases (six cleanup, one GC allocation pressure); three additional negative layout regression tests. Expected 150 regression tests and 86 gate rows. Supplementary atomic evidence is linked to actual gate rows; unexecuted cases are not marked PASS.

Open: runtime panic unwinding, double panic, dynamic cleanup stack, language-level resource API, qualified types/constructors, complete specialization rewriting, precise GC liveness and byte quotas, full atomic evidence, independent approval. Rust 1.75 remains the declared minimum, not tested here. No new dependencies. No AST fallback.
