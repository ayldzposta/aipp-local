# Exact transfer history on exceptional paths

AI++ 0.1.29.7.2.5.119-Fix1, branch `formal/tac-graph` from 530921e. Targets PO-01, PO-02 and GAP-11. Runtime and gate profile commit fe014a3.

## Checker boundary

Use `semantic_correspondence::tac_check_history(m, trace, output, budget)` for exceptional paths that require exact overwrite or collection checks. Existing callers of `tac_check` keep their previous fail-closed contract, including the historical overwrite rejection test. Existing capacity predictors retain the successful-terminal restriction for a no-failure prediction. The new checker excludes allocation and resource failures, rollback and transfers during pending unwind. It charges a shared bounded budget and still requires semantic, cleanup and DLC validation.

The independent MIR replay applies the liveness map at the actual program point. It prunes the active frame on a sweep and the suspended caller after copying arguments. The return event must match the resulting slot, including absence after pruning. The history check binds frame identities, source, destination, old and new values via allocation identity. Collection sequence, roots and survivors must match independent predictions. The semantic audit reconstructs edges from allocations and checks the reachable graph, including repeated references.

## Mathematical scope

The overwrite model describes the remaining slot after a finite sequence of keep decisions. The graph model defines reachability inductively from roots and edges. For arbitrary finite inputs and search fuel, exactClosure proves that each object belongs to a certified survivor list exactly when reachable. Acceptance requires all roots, closure under every edge and a reachability witness for every survivor. Exhausting the search bound cannot justify dropping a reachable node. The prunedButReachable theorem separates a cleared destination from a live object reached through another parent.

The Rust graph test constructs nested lists at depths 2, 3 and 5, with two references per parent to the same child. It independently varies the outer root, the read of the new destination and a second panic during cleanup. Dispatch 256 collects while the caller is suspended. Allocation ordinals name the handles. Each of the 24 executions checks the previous value and returned handle, output, terminal state and exact budget boundary. Tampering with a prior or survivor is rejected. Root and edge deletion are challenged when the outer list is live. An empty prior with an indirectly reachable old object is a valid execution.

The Lean driver checks the exact scenario matrix and binds each observed edge list, root list, prior presence and terminal class to the fixture shape. It separately proves exact survivor membership for every object ID for each trace. The Rust assertion checks the identity behind a present prior. The observed survivor graph omits unreachable allocations. General model proofs apply to the supplied graph. Correspondence with the production collector is bounded to the replayed executions. Neither the full liveness solver nor all Rust heaps are universally verified.

## Reproduction

Use the pinned toolchains and fresh output paths. Run python3 -B scripts/p2_graph.py OUT/graph and python3 -B scripts/p2_overwrite.py OUT/leaf. Run scripts/p2_result.py and scripts/p2_return.py with separate fresh output directories to exercise the shared TAC harness. The graph driver parses stdout from cargo test --locked --offline --test tac_graph -- --nocapture. The replay archive omits compiled probes. Logs of intentionally rejected Lean controls are separate from the checked positive proof inventory.

## Verification record

G4 passed at fe014a3. Technical exit 0, release exit 1, atomic exit 2 and CTR exit 0. All five modes passed 790 tests each. Source inventory 855, historical checks 58, public and extended axiom inventories 148 and 169, production replay 4202 and historical replay 4458. The six gate controls passed against the fresh packet. Recheck with python3 -B scripts/verify_gate.py EXTRACTED/g4 52fdab9bf0238eb3537d460cbd7522c942713126722022406673acc1fd98fcf8.

The supplementary proof and return harness commit 067dc69 was tested separately after G4. The G4 packet was verified again on this commit. The graph inventory contains 65 axiom-free entries (eight reused overwrite proofs, nine graph proofs and 48 generated results). Six graph mutations failed as required. The 24 scalar and direct-alias replays also passed exact-history TAC including all 12 exceptional overwrites. The Result and Return replays matched the archived inputs and observations. The graph test initially used an invalid cleanup registration block. It now ends that block with a jump as required by MIR verification.

GC and feature freezes remain active. Ten production blockers remain open. Production is BLOCKED. No GAP, PO or blocker is closed. No normative promotion. Independent acceptance is pending. Follow-up work can bind pressure collections with temporary roots and exceptional rollback to the graph model.
