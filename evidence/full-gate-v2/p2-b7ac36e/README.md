# Automatic MIR projection for the P2 replay

AI++ .119-Fix1 candidate on formal/p2-automatic-projection, b7ac36ef7d6541797f694889ea0ea0d7a847a727. Technical checkpoint for PO-01, normal PO-02 and GAP-11. No production or historical source changes.

## Mapping and checks

The Rust probe verifies each lowered Mir and projects every block in order, including both branch targets. Each terminator becomes the last operation of the corresponding Lean block. The initial slot count comes from the MIR. The projector preserves scalar literals, copies, Int addition operands, unary call destination, target, parameter and argument, prints, branches, jumps and return sources. It discards diagnostic spans for this normal-path model. Unsupported types, instructions, call arities and terminators fail closed.

Independently, scripts/p2_projection.py decodes the complete Rust Debug dump using a restricted grammar. The uninstrumented and instrumented probes must agree, the dump and bytes must match the existing fixture pins, and both projections must agree exactly before insertion into the certificate. The two fixture names, trace lengths and output expectations remain regression controls. The emitter works on the supported MIR subset. Adding fixtures still requires registering their inputs and expectations.

## Reproduction

From the repository root with a new temporary directory in tmp and the pinned environment, run

~~~bash
python3 -B scripts/test_p2_projection.py -v
python3 -B scripts/p2_steps.py "$tmp/proof"
python3 -B scripts/p2_observe.py
bash scripts/p2_replay.sh "$tmp/rank"
~~~

All exited 0. Four projection tests include eight altered mappings, five unsupported dumps and a changed fixture pin. The Rust test covers invalid MIR, subtraction and unsupported call arities. Six malformed Lean replays failed at reflexivity as expected. The prior argument controls and all 43 Rust integration tests passed.

The two generated programs span eight blocks. Lean verified 31 dispatch observations and final bytes without axioms. The states file matched the previous packet byte for byte. A one-time migration check in Comparison.lean proved both program equalities against the declarations extracted from the archived a4a43d4 Replay.lean. The new runner does not read those declarations. Running lean on the extracted Comparison.lean reproduced the four exact axiom records.

G4 packet db00d7e was revalidated with 853 source entries and five controls. No fresh G4 build was run for this verification-only change. The projection agreement is an executable check. Rust serialization, the observation hook and the mapping rules remain trusted. General refinement, exceptional edges and roots remain open. G5 pending, production BLOCKED.
