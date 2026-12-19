# Joint audit for successful allocation histories

AI++ 0.1.29.7.2.5.119-Fix1. Branch `verification/joint-allocation` from 5b9011d. Implementation 96a41e547e76dd96fb5ea29e52792ae4b7c120e1. Targets PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed. GC and feature freezes remain active.

## Audit boundary

In fit-cd37442 a forged final byte total passed tac_check_history alone. The shared check in scripts/p2_joint.rs now accepts a complete history only when three checks on the same MIR, trace and output succeed. It reads the active accounting layout before fixture limits go out of scope. It caps the caller's verification budget at 20 million units and passes only the remainder to the next layer. A failure in any layer returns an error. Only the successful path returns an AttemptReport and the final budget remainder.

| Check | Evidence checked |
| --- | --- |
| audit_attempts | Pressure, roots and survivors, charges, bytes before and after collection and after allocation |
| audit_tokens | Ordered ownership events, frame and allocation identity, destination and handle in the next step |
| tac_check_history | MIR execution, output, transfers, cleanup and terminal behavior |

The shared acceptance check includes completed allocations followed by interrupted returns, unhandled faults and double faults. Allocation failures retain the separate prc_check path. Six isolated allocator probes lack a MIR history. They continue to use their existing checks. Script-specific assertions and standalone negative controls remain in place.

This change closes the single-field byte-count gap for the replayed histories in the verification harness. The original production TAC entry point is unchanged. Calling it alone still does not authenticate the attempt ledger. The checks do not supply a universal Rust proof or an independent oracle for every possible coordinated forgery of ABI charge inputs. The historical Lean models and theorem inventories remain unchanged.

## Regression controls

Each original trace with allocations is accepted before corruption. The verification helper changes the last attempt's final byte total, removes its post-collection count, changes a charge, replaces the last ownership event with Aborted, changes the owning frame, then combines a byte change with missing ownership. Each edit starts from the original trace. Altering only the output exercises TAC with valid resource evidence. Each of the seven controls requires SemanticMismatch, so an unsupported history or exhausted budget cannot count as rejection. Histories with allocations and fewer than 128 steps also check exact exhaustion and a one-unit shortfall. Observer builds repeat checks and are excluded from totals.

The early standalone runner initially miscounted rows because the Rust test harness prints a prefix on the same line. JOINT and SCALAR records now start on their own lines. An ambiguous insertion point in the return probe was narrowed to the unique original positive assertion. Both issues were fixed before the recorded replay.

## Reproduction

Use Rust 1.75.0 and Lean 4.19.0. Run python3 -B scripts/p2_joint.py OUT/joint from the repository root with a fresh output path. It creates disposable copies of two historical tests and the overwrite and return probes. Return coverage includes both Result branches. Run python3 -B scripts/p2_NAME.py OUT/NAME for each of pressure, dual, frames, mixed, interrupt, unwind, retry, combined and fit. The shared module is added only in disposable builds. In each JOINT row the four numbers give the trace length, committed allocations, final ledger bytes and consumed budget.

## Verification record

The shared audit passed 201 allocation-bearing histories with 1386 commits, plus 20 scalar controls. All 1407 altered histories were rejected. Exact budget and one-unit-short controls passed on 33 histories. The 137 allocation histories in the scheduled GC and cleanup fixtures include 9 pressure, 18 dual, 6 suspended frame, 8 mixed exit, 56 interruption, 32 unwind and 8 periodic exact-fit cases. The other 64 comprise 3 prior transfer, 24 graph, 21 return or Result and 16 overwrite cases. Nine earlier suites reproduced all 27 observation, generated proof and axiom comparisons against fit-cd37442.

Technical G4 passed with 790 tests per mode across five modes, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No normative promotion or GAP, PO or blocker closure. Independent acceptance remains pending.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 865178d64e1f7577f568ca575b5674778557bd87ea7522bfc1da2378a2a7b744. Run python3 EXTRACTED/compare.py from the repository root to repeat the archive comparisons and coverage counts. The suite logs contain intentional negative elaboration controls. Only positive axiom inventories are compared.
