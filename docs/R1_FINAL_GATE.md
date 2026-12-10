# R1 final gate — 0.1.8
Basis: REQ v1.0.0-rc.1 EXE-001, MOD-001, CTS-001–004 and §51.
Status: APPROVAL BLOCKED. This is a stabilization candidate, not a completed R1 release.

Changes: explicit Unit main accepted by scalar MIR; verifier caps 1024 blocks, 4096 slots and 65536 instructions; canonical module graph checks already-loaded modules before applying count limit. These source changes are uncompiled. Limits are proposed engineering defaults, not approved requirements. Verifier caps do not establish a security boundary.

Evidence: release_gate.py records tool versions, build/test outputs, binary hash, 14 inherited source acceptance fixtures and 8 exact-output/exit/diagnostic cases on each of AST and MIR. No stale binary used if build fails. The runner intentionally exits nonzero while full approval is blocked. The 479 proposed RTM scenarios are not executable coverage. The 14 source fixtures retain category-level negative oracles.

Open blockers: actual Rust compilation and regression results; full generic specialization and aggregate generics; MIR calls and full semantics; GC roots and cleanup; Decimal R1/R8 decision; namespace isolation and type exports; complete atomic oracles/API approval; independent baseline and product approval. EXE-001 AOT equivalence cannot be demonstrated by scalar AST/MIR tests. Trusted input only. No production security claim.
