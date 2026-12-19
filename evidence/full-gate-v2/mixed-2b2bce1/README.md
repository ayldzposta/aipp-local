# Mixed normal return and Result propagation across consecutive GC events

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/mixed-gc` from 73df85f. Verification commit 2b2bce1e3951b26d8e06b6757b2f9b9a85f2619c. Technical targets PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed. Runtime, compiler semantics, GC policy and historical sources remain unchanged.

## Exercise the distinction between an Err value and an exit reason

The Rust driver generates AI++ functions returning Result[String,String] and invokes the real source lowerer. A normal exit explicitly returns Err(s). The propagation path constructs Err(s), applies the question-mark operator and creates a new Err wrapper for the same error string. A sentinel print on the success branch must never execute. Using Err in both paths prevents the tag alone from identifying the exit reason. Each level has a distinct string. An outer cleanup calls the next function while retaining its own pending exit.

| Stack order from outermost to innermost | Source mask |
| --- | --- |
| Propagation, normal | 1 |
| Normal, propagation | 2 |
| Normal, propagation, normal | 2 |
| Propagation, normal, propagation | 5 |

The least significant bit is the outermost exit. Each arrangement is checked at dispatches 256 and 512 under object, byte and combined pressure, plus an exact-fit control. Padding is inserted before any allocation in the verified MIR. All 24 dual collections end with capacity rejection before transfer. The eight periodic-only controls complete all returns in reverse stack order, with the exact destination taken from each suspended Invoke. The caller then prints its original string.

## Binding and proof boundary

Frame observations use frame ID, registration, slot, allocation ordinal and exit kind. The active continuation at each owner's last dispatch supplies the kind. A second temporary build reads the actual continuation stack immediately after the scheduled collection and after the pressure attempt, before handling the failure. It compares frame IDs, slot contents, registration, payload order and handle identity with the pre-dispatch trace. It additionally inspects each Err tag, verifies the exact text for that frame and checks the wrapper-to-string edge. The two builds must produce identical ordered observations apart from 56 required post-event records. The observer is injected only into a temporary copy with a pinned MIR digest.

The Lean model uses the source pattern to reconstruct wrapper ordinals, edges, exit identities and successful transfer order. For a propagation exit the new wrapper is distinct from the original wrapper even though both point to the same string. The model uses the observed numerical slot indices and independently checks lookup against the frame bindings. The general theorem simultaneous requires both reason-tagged members, binding agreement, coverage of the bindings by the scanned roots, and valid closure certificates for the same roots and graph. It yields both slot lookups and simultaneous survivor membership. The allSaved results extend retention to every saved value and reachable descendant. Every dual case supplies explicit membership witnesses for both exit kinds. The pre-dispatch projection is bound to the post-collection state by the Rust observer.

The positive inventory contains 34 reused proofs, four new general results and 256 generated results (nine per dual case and five per exact-fit control). The initial membership proof using automated decision triggered the exact dependency audit for 24 pairs. Explicit list constructors removed those dependencies. Only the corrected 294-entry axiom-free inventory is counted.

Rust controls challenge a substitution of the original Err for the new wrapper, reordered payloads, changed exit reasons, missing roots at either collection and premature writes. Each case checks the exact budget and the rejection of one unit less. Eight deliberately invalid Lean inputs exercise reason swaps, wrapper substitution, owner order, stale slots, lost roots or edges and premature transfer. Their expected elaboration failures are separate from the positive inventory.

The proof concerns preservation under the stated graph and binding conditions. Rust correspondence is bounded to these programs, pressure limits and fixed scheduling boundaries. Capacity rejection ends at RUN004. The tests make no claim about continuation after failure, arbitrary heap shapes, or universal Rust correctness.

## Reproduction

Run `python3 -B scripts/p2_mixed.py OUT/mixed` with pinned toolchains and a fresh folder. The shared fixture and observer regressions are scripts/p2_frames.py, scripts/p2_dual.py and scripts/p2_pressure.py with independent output directories. The mixed log contains both Rust builds. The positive proof is mixed/Mixed.lean and its expected output is mixed/axioms.txt.

## Gate record

Technical G4 passed at 2b2bce1 (exit 0). All five Rust configurations passed 790 tests each. The gate checked 855 source hashes, 58 historical checks, 148 public and 169 extended axiom entries, 4202 production cases and 4458 historical cases. Six gate controls passed. Release exit 1 and atomic exit 2 retain production BLOCKED. CTR exit 0. All 102 previous observations, generated positive proofs and axiom inventories matched the frames-c17cffc archive.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 f2cab6fc1f3ca5f870f3036496a55a5f4ad84dacb37840c56ee34f978f63cde8. Check EXTRACTED/mixed/Mixed.lean with Lean 4.19.0 and compare its output with EXTRACTED/mixed/axioms.txt. The diagnostic log check.log inside the archive records the earlier dependency audit failure. The final mixed.log contains the corrected proof inventory and expected negative control results.

Ten production blockers remain open. GC and feature freezes remain active. No normative promotion or GAP, PO or blocker closure. Independent acceptance is pending.
