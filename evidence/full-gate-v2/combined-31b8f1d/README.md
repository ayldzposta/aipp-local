# Two collections and failed allocation on one unwind dispatch

AI++ 0.1.29.7.2.5.119-Fix1, branch `formal/combined-unwind` from ccea9e1, implementation 31b8f1dcb8d4b8944817d45773ff63d051a79963. Verification scripts only. Targets PO-01, PO-02, PO-09 and GAP-11.

## Mathematical scope

The Lean theorem combinedSafe in scripts/P2Combined.lean composes stableFailure with outerReachable. It assumes two valid scans with the same distinct roots, object edges and waiting wrapper identities, a retained destination, an unchanged charge schedule and a request still exceeding capacity immediately after periodic GC. The first scan may reclaim objects. Both certified survivor sets have the same membership, hence the second scan cannot lower the ledger further. The composed result records periodic then pressure, unchanged post-periodic bytes, no issued handle and an unchanged destination. Every object reached from a waiting wrapper survives both scans. The statement is conditional and does not prove universal Rust correspondence.

For each observed pair, the Lean schedule check reconstructs both expected scans and the output prefix from the exit pattern. The scan check validates the certificates and checks that temporary operands are already rooted. The failure check calculates both ledgers by allocation ordinal, applies compose and checks the cause, exact limit boundary, phase order and rollback against the trace. The measured host charges are inputs.

## Execution and limits

Run `python3 -B scripts/p2_combined.py OUT/combined` under Rust 1.75.0 and Lean 4.19.0 with a fresh output directory. The driver checks the production MIR digest and adds a fixture in a temporary build. It lowers nested normal Err returns and question-mark propagation. After the original panic or division by zero, verified MIR padding in the selected fallback schedules the failing list instruction on dispatch 256. The earlier successful allocation and failure prefix retain their original identities.

The same TraceStep must contain exactly two collections and one rejected attempt. The first collection has no temporary operands. In 24 cases the pressure scan appends two aliases of the same rooted text to the raw roots. The other eight use an integer list after the deepest frame pops. Comparing raw root lists or graph visitation order in initial probes failed because aliases change the traversal. The final checks require the exact appended temporary sequence, compare graph nodes independent of visit order and retain the order and multiplicity of every child list. The observer build checks actual outer slots, continuation kinds, wrapper tags and child strings immediately after each scan.

The Rust failure checker prc_check verifies the trace. Ownership must progress through Created, Protected, Aborted. The RUN004 trace ends on the failed instruction without a return transfer. Later frame disposal is outside the trace. The reference suite without periodic GC provides a differential check of when reclamation occurred. The comparison requires identical pending exits, roots, edges, survivors, temporary lists, charges, output, failure causes and rollback. The pre-attempt byte counter is sampled after periodic GC.

## Verification record

Both builds passed 32 cases, 64 collections and 72 outer entries per phase. Object count alone blocked 8 requests, bytes alone 16 and both limits 8. The periodic sweep reclaimed 485 bytes in four cases and 616 in four more. No pressure sweep reduced the ledger further. All 24 occupied slots retained their lists. Eight empty slots remained empty. Each build rejected 384 corrupted histories, including reversed or missing scans and forged ownership. Lean checked 142 axiom-free records including combinedSafe and 96 case checks. Eight invalid controls failed as expected. Seven earlier suites matched all 302 prior observations, generated proofs and inventories from retry-37719fa.

Technical G4 passed with 790 tests per mode across five modes, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No normative promotion or GAP, PO or blocker closure. Independent acceptance remains pending. GC and feature freezes remain active.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 b68bbeb35b700cf72d30b3b11a703727ac6fd1c1065ec97df4a59f58974ea161. Run lean EXTRACTED/combined/Combined.lean and compare stdout with EXTRACTED/combined/axioms.txt. Run python3 EXTRACTED/compare.py from the repository root to repeat the seven-suite and differential comparisons.
