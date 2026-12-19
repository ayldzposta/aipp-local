# Independent MIR allocation cost checks

AI++ 0.1.29.7.2.5.119-Fix1. Branch `verification/mir-allocation-cost` from 3b6ea24. Implementation ad451b261f51cec8bdd75262d2e47c6e381aaa73. Targets PO-01, PO-02, PO-09 and GAP-11. Only disposable verification builds include the new module. Production sources, GC policy and accepted evidence are unchanged.

## Acceptance rule

scripts/p2_joint.rs first invokes scripts/p2_cost.rs. The independent exceptional interpreter executes the MIR under the caller's remaining verification budget and supplies dispatch indices and logical object edges. The calculation reads no recorded handles, byte counts, requests or charge fields. It reproduces the pinned host allocation strategy for cloned text, wrapper tags and lists, including inline singleton storage and capacity growth for multiple elements. The expected charge adds the host object size, payload capacity in bytes and reference vector capacity times handle width. All size products and sums are checked.

For each allocation the recorded request must match both independently predicted capacities. The resource observation must also match those capacities and the computed charge. These checks precede ledger, ownership and TAC verification under the same capped budget. The independent interpreter verifies MIR input and the downstream checks still bind execution, GC, terminal output and transfers.

The scope is the existing TAC success-history subset (Text, List and Wrap), including histories ending in panic after completed allocations. The results measure the project's accounting model on Rust 1.75.0 with the active ABI. They do not estimate allocator overhead or process RSS. Truncated allocation-failure prefixes continue to use the separate PRC contract. The standalone production TAC entry point remains unchanged. No universal Rust proof or normative promotion is claimed.

## Differential regression

The coordinated test uses a real MIR trace with a UTF-8 literal with spare source capacity, scalar and managed list elements, repeated references, lengths 0, 1, 2, 3, 4, 5, 8 and 9, and scalar and managed Some wrappers. It changes one request and the corresponding resource observation, charge, final bytes and every later affected byte counter. A second family changes edge capacity. A third exchanges spare edge capacity for payload bytes at constant charge. For each forgery the previous three checks must all accept, then the new composition must return the dedicated MIR cost mismatch. The unaltered trace must pass with exact budget and fail one unit below.

The earlier successful allocation suites additionally change each history's last payload request, observed payload, charge and resulting total together. They require the cost-specific mismatch even if a changed charge would also exceed the active limit. The 43 differential controls are distinct from these wider tests. The previous seven mutations per history remain in place. Extra observer runs are excluded from totals.

## Verification record

All 43 coordinated differential histories passed the earlier checks and failed the independent cost check (19 payload, 19 edge and 5 unchanged-total variants). The main replay passed 201 histories with 1386 committed allocations and 20 scalar controls. Its 1608 rejected histories include 201 new coordinated edits. Exact budget and one-unit-short controls passed on 33 histories. The nine earlier suites reproduced all 27 observation, proof and axiom comparisons against joint-96a41e5. Joint trace length, allocation count and final ledger bytes matched. Verification work units increased as expected for independent replay.

Technical G4 passed with 790 tests per mode across five modes, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No closure or normative promotion. Independent acceptance remains pending. GC and feature freezes remain active.

Run python3 -B scripts/p2_joint.py OUT/joint under Rust 1.75.0 and Lean 4.19.0 with a fresh output path. Repeat scripts/p2_NAME.py OUT/NAME for pressure, dual, frames, mixed, interrupt, unwind, retry, combined and fit. Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 1da58678dac238d0c6a220b060121e704e346b6cf1bc59f7878a9cd4e89ef754. Run python3 EXTRACTED/compare.py from the repository root to repeat the archive comparisons and coverage counts. The suite logs contain intentional negative elaboration controls. Positive axiom inventories are recorded separately.
