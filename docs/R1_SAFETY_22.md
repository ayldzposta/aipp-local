# v0.1.22 partial implementation

MIR builtin operations: replace, conversion (Int/Bool/Decimal/String), Int math, functional list operations. Added pre-substitution node budget (4096 per outgoing call), Linux regular-file link-count check (not proof of provenance). Existing 196 tests unchanged. New tests unexecuted.

Open: full AST monomorphization, signature/closure verifier, cross-module completion, lifecycle dataflow, resource/heap byte quotas, root liveness, cleanup CFG verification, CLI quotas, concurrent filesystem stress, special-device side effects, GC stress. Hard-link count check is not a sandbox. Rust 1.75 not run.
