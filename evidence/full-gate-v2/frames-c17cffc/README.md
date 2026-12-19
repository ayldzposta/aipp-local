# Suspended callers and pending returns during consecutive collections

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/dual-frame-roots` from 03fc496. Verification commit c17cffc9c3fc2b9c0d445c04e093f7e12d7c675d. Technical targets PO-01, PO-02, PO-09 and GAP-11. No production source, collector policy or accepted formal source changed.

## Execution and identity

The main frame holds a string read after the call. Each callee obtains a list from a completed helper, then enters a return cleanup that invokes the next callee or allocates at the selected dispatch. The returned lists have two references to a string that is no longer a direct root. The outermost caller is suspended. At depths above one, outer return cleanups are themselves suspended while retaining their pending payloads.

The matrix uses 1, 2 and 4 pending returns (2, 3 and 5 active frames) at dispatch 256 and 512. Padding precedes allocation. Completed helpers leave gaps in frame IDs. A frame ID must therefore be checked independently of its position in the active stack. Opaque handles are renamed by allocation order. The binding tuples record frame, slot and object. Pending tuples record frame, cleanup registration, slot and object. Transfer tuples record source frame, parent frame, destination and object.

| Mode | Collections at target | Observable endpoint |
| --- | --- | --- |
| Object capacity | Periodic and pressure | RUN004, no pending return transferred |
| Byte capacity | Periodic and pressure | RUN004, no pending return transferred |
| Both limits | Periodic and pressure | RUN004, no pending return transferred |
| Exact fit | Periodic only | Returns commit from innermost to outermost and the caller prints its original string |

There are 18 dual cases and six exact-fit controls. In the failure cases the objects remain reachable through both collections. The allocation fails before the pending returns can commit. This guarantee ends at the observed failure boundary. It does not assert continued execution after RUN004.

## Proof and observation boundary

P2Frames.lean builds on the certified graph and byte ledger in the preceding verification packages. lookupMember links a slot lookup to its frame binding. bindingRoot requires the frame scan to include the referenced object. liftPath lifts a path from one object to the full root set. bothSweeps proves retention of every object reachable from a bound slot in two certified survivor sets. pendingProtected applies these facts to saved values whose owner and slot match the frame map. Registration identity and order are checked against the independent fixture layout.

The general results assume the same normalized root set and edges in both certificates, and that the scan covers the bindings. For each dual execution Lean checks these conditions against both events. The list elements are reachable only through edges. The model binds both allocation outcomes and ordered transfer records to the observed case. It does not derive a universal Rust stack invariant.

Production trace records precede dispatch. The driver therefore runs two temporary test builds. Both use the pinned MIR source with the same test-only fixture and FrsLimits. The second adds read-only checks after the periodic sweep and after the allocation attempt with pressure, before handling its result. It checks each saved frame ID, actual slot, resolvable handle and ordered payload against the pre-dispatch record. The checks run at 24 periodic and 18 pressure boundaries with pending returns. The script requires the full ordered observation output to match the uninstrumented fixture plus precisely these 42 checks. No instrumented source is installed in the checkout.

## Reproduction

Use the pinned toolchains and fresh directories. Run `python3 -B scripts/p2_frames.py OUT/frames`, `python3 -B scripts/p2_dual.py OUT/dual` and `python3 -B scripts/p2_pressure.py OUT/pressure`. The frame inventory consists of 29 reused proofs, five new general results and 168 generated results. The exact inventory requires 202 axiom-free entries. Nine deliberately invalid Lean controls challenge caller presence, slot binding, ownership, registration, payload order, both root scans, a child link and an early write. Their expected compiler diagnostics are excluded from the positive inventory.

Rust mutations challenge missing roots and lost descendants at either sweep, forged pending values, reordered payloads, a missing saved slot, a premature write and incorrect final transfer. The checker must pass at the exact budget and fail one unit below it.

## Gate record

Full Gate v2 technical PASS at c17cffc (exit 0). Each of the five supported Rust modes passed 790 tests. The gate checked 855 source hashes, 58 historical checks, 148 public and 169 extended axiom entries, 4202 production cases and 4458 historical cases. Six gate controls passed. Release exit 1 and atomic exit 2 retain production BLOCKED. CTR exit 0. The prior 48 dual and 30 pressure observations, Lean inputs and axiom inventories matched the dual-32751a6 archive.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 c2f5bbfe8ec075ad0369cf72f5dfde2c6f1fc339174a4de728a3abb26c431a8b. Check EXTRACTED/frames/Frames.lean with Lean 4.19.0 and compare its output with EXTRACTED/frames/axioms.txt. See frames.log for both Rust builds and the post-collection checks. The expected failures in negative controls are separate from the positive Lean inventory.

Ten blockers remain open. GC and feature freezes remain active. No normative promotion or GAP, PO or blocker closure. Independent acceptance is pending.
