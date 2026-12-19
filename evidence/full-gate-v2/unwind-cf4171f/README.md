# Repeated garbage collection during exceptional stack unwind

AI++ 0.1.29.7.2.5.119-Fix1, branch `formal/unwind-collections` from a0e2437, implementation cf4171f5729cd77668a00c18fcb64464e62c8f58. The targets are PO-01, PO-02, PO-09 and GAP-11. The patch adds verification scripts only. Production sources, accepted formal sources and historical evidence are unchanged.

## What the proof establishes

In scripts/P2Unwind.lean, outerReachable applies to any finite history of valid scans. At each scan the pending wrappers must be rooted and the survivor list must pass the graph closure certificate. Every object reachable from any waiting wrapper then belongs to that scan's survivors. The graph and roots can change between scans. This implication assumes the scan data. The model does not prove that every possible Rust execution emits valid scans.

For each recorded history, shape reconstructs the ordered pending frame, registration, wrapper ordinal and exit kind from the source pattern. It also checks the exact root set, edge multiset and survivors. The active unwind frame f has already cancelled its own exit. Its local objects can still be rooted. Only frames 1 through f-1 have suspended exits. The next scan excludes objects owned exclusively by popped frames. The first scan includes the list with two references to the same string. Propagation creates a fresh Err sharing a string with its original wrapper. Closure checks the hypotheses above. Outcome binds each pending snapshot to the interruption model and checks output, final error and abort state.

## Execution boundary

Run `python3 -B scripts/p2_unwind.py OUT/unwind` with a fresh output directory under Rust 1.75.0 and Lean 4.19.0. The driver uses a disposable copy of the pinned MIR implementation. The test lowers nested functions and inserts integer padding into verified MIR to schedule collections. At dispatch 256 a list allocation succeeds. Panic or division by zero interrupts the exit cleanup. The fallback runs under Unwind and triggers periodic GC at dispatch 512. A periodic-only run continues at 768 and, for depth four, 1024. Pressure runs allocate an integer list at dispatch 516 after the first frame pop, while the object limit is still full. At depth four another periodic scan follows at 768. Scheduling pressure after an intervening periodic scan in an initial depth-four probe failed to trigger pressure because space had already been reclaimed. The final test checks the actual trigger and successful retry.

The uninstrumented trace is checked by tac_check_history, audit_tokens and audit_runtime_attempts. A second build observes actual frame slots, handles, reasons, Err tags and string contents after GC and compares the replay rows. No pending return may be transferred. All terminal payloads and frame handles must be empty. Mutations remove a root, survivor or collection, or restore a cancelled payload. Lean controls additionally check lost edges and stale objects. Expected failed elaborations are excluded from the positive inventory.

## Verification record

32 executions at depths three and four covered 16 unhandled faults and 16 double-fault aborts. The 80 unwind scans comprise 64 periodic and 16 pressure events, with 144 pending entries across the scans. Both builds passed. TAC rejected 320 altered histories per build. Lean accepted 140 axiom-free records including the general theorem and 96 case checks. Five invalid controls failed as expected. The five earlier suites matched all 190 prior observations, generated proofs and inventories from interrupt-5118306.

Technical Full Gate v2 passed with 790 tests in each of five configurations, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No normative promotion, GAP, PO or blocker closure. GC and feature freezes remain active. Independent acceptance is pending.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 bfdbb7abaa39285fc8ceac9e6a941b2b6bade91bd8f15c2e680f612ddf578f13. Run lean EXTRACTED/unwind/Unwind.lean and compare stdout with EXTRACTED/unwind/axioms.txt. Run python3 EXTRACTED/compare.py from the repository root to repeat the prior archive comparison. The next engineering step is to test failed pressure retry and rollback during active unwind.
