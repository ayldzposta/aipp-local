# v0.1.6 — Typed IR and module linking

Experimental implementation, not R1 approval. Based on v0.1.5 and candidate TYP-003/MOD-001.

- `hir`: checked tree with expression types keyed by virtual byte span and node kind. Declaration signatures remain syntax nodes; this is not a fully typed HIR or CFG/MIR.
- Each planned generic instance receives a separate body tree with substituted expression types. No specialized call-target rewriting or executable monomorphization yet; interpreter uses shared AST.
- `check-project` and `run-project`: dependency-first linking, qualified function calls through last-segment aliases, internal deterministic names, local function calls, unique virtual source offsets. Imported modules currently allow only functions and imports. Entry aggregates remain supported by existing checker. Namespace shadowing is conservatively rejected across a function. Full nominal type isolation/export is not implemented.
- Root is entry parent; resolver and linker read files separately. Trusted static projects only; no race-safe filesystem sandbox. Diagnostics from linking are virtual offsets or zero, and parser errors may still use file-local offsets. HIR output includes source ranges.
- Existing GC safepoints, Decimal128, generic aggregates, full cleanup and baseline approval remain open. No MIR or LLVM output.

## Verification
Three new Rust tests: concrete_body, linked_execution, missing_export. All NOT-RUN because cargo/rustc are unavailable here. RTM structural validator 10/10 passed; shell syntax passed. These do not establish compiler correctness.
