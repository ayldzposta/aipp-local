# v0.1.23 — Core Compiler Debt Closure

Development candidate, not R1 approval. Baseline ZIP SHA-256 ab3a3afe1c5a927739d147a29ac59d6bbbe202a73de58c2f1faa0c200d60344d; 70 reported source hashes matched baseline archive. All 28 existing test files unchanged.

| ID | Implementation status (not execution evidence) |
|---|---|
| DEV23-01 | Partial: concrete HIR signatures and MIR instance-keyed entries; AST remains erased, no native emission. |
| DEV23-02 | MIR cache includes explicit Instance identity. |
| DEV23-03 | Partial: verifier rejects missing generic call identity; symbolic templates retained. |
| DEV23-04 | Concrete call argument count, argument types and return type checked against signature table. Not a full adversarial IR verifier. |
| DEV23-05 | Concrete nominal arity and recursive type closure checked on executable HIR annotations and signatures. Missing annotations and arbitrary malformed HIR not exhaustively checked. |
| DEV23-06 | Nested generic list-return regression added. |
| DEV23-07 | Existing recursive tests retained; no new recursion algorithm. |
| DEV23-08 | Existing linked generic test retained; linked names use same signature mechanism. No new module isolation algorithm. |
| DEV23-09 | Transitive nominal layout worklist follows fields/payloads including nested containers; dedup and bounded depth/count. Not physical ABI layout. |
| DEV23-10 | Initial queue and signature/field substitution cost checks added. Not a total compiler memory quota. |
| DEV23-11 | Five malformed HIR regression cases added. |
| DEV23-12 | One new differential pair. |
| DEV23-13 | One supplementary TYP-003 evidence row; full atomic coverage remains open. |
| DEV23-14 | Baseline hashes and test preservation checked; Rust/MSRV execution blocked (toolchain unavailable). |

Planned 219 tests, 163 gate checks, 74 differential pairs, 54 supplementary rows. Actual local gate: 1 PASS, 0 FAIL, 162 BLOCKED. Only structural RTM check executed successfully. No claim of Rust compilation or test success. Run clean Rust 1.75 offline test and verify.sh locally. Existing resource/GC/security debts unchanged. No new language or standard library feature.
