# Destination overwrite and old object retention

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/tac-overwrite` from 680586f. Verification commit 0ab2642985f4b745249919af6f672ef5f00564ef. Scope covers PO-01, PO-02 and GAP-11. The Rust runtime, existing TAC contract, accepted formal sources and historical evidence are unchanged.

## Model and correspondence

A slot can be empty, scalar or a managed reference. In scripts/P2Overwrite.lean, history folds a list of keep decisions over one slot. For an arbitrary finite list, an initially empty slot stays empty, a scalar survives pruning, and a reference is present exactly when all decisions keep it. The overwrite theorem records this effective prior and replaces just the selected slot for an arbitrary store. No later allocation or intervening write is modeled within the decision list.

For leaf objects, removing a dead slot leaves exactly the contribution of the other roots. A second direct alias suffices to preserve the object. In the concrete projection the old string is allocation zero and the returned string is allocation one. A live alias in slot 2 is read after return. Only slot 0 is overwritten.

| Sweep timing | Slot 0 read after return | Prior at transfer | Old string survives |
| --- | --- | --- | --- |
| Before Invoke | either | empty | only with alias |
| During child call | no | empty | only with alias |
| During child call | yes | old handle | yes |

At Invoke, the destination is a definition. Its previous value is dead before dispatch when no argument reads it. The suspended caller uses the resume point's liveness map instead. Reading the new value on resume can therefore keep the old handle until the transfer. The projection assumes these liveness decisions. It does not verify the liveness solver for arbitrary MIR.

## Executed checks

Run `python3 -B scripts/p2_overwrite.py /path/to/fresh-output` from the checkout with pinned Rust and Lean. The probe verifies MIR and calls mir::run_exceptional_trace. It checks source, caller, target, output, terminal state and returned identity. Managed cases require one non-pressure sweep at dispatch 256 and check slot 0 in the next frame snapshot. Only the old object's membership is projected into the root and survivor Boolean fields. Scalar cases use integer values 7 and 42 with two padding placements.

The 24 rows comprise 16 managed and eight scalar executions, split equally between normal completion and a later unhandled panic. Eight model theorems and 24 generated equalities have empty axiom inventories. Six altered Lean observations are rejected. The 12 successful traces also pass TAC and reject a forged prior. Exceptional cases are checked through the observed projection and Lean replay. Existing tac_check still excludes exceptional overwrites and collection paths.

The projection covers direct roots and leaf strings. It does not establish transitive graph reachability, pressure collections, all possible MIR programs or universal Rust refinement. Independent acceptance remains pending.

## Gate record

Full Gate v2 passed technically (exit 0). The five Rust configurations passed 789 tests each. The historical lane passed 58 checks. Public and extended axiom inventories were 148 and 169. Production and historical replays covered 4202 and 4458 cases. Release and atomic exits were 1 and 2 with ten open blockers. GC and feature freezes remain active. No normative promotion, requirement closure or production approval.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 896a029c1c91d9faaba8953756ece2dcc2a40a185ac8970c9e209aba532bc1d9 followed by lean EXTRACTED/replay/Overwrite.lean. The compiled observation binary is omitted. The replay driver rebuilds it from source.
