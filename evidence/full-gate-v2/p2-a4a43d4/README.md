# P2 bounded transition evidence

AI++ .119-Fix1 candidate, formal/p2-step-replay, a4a43d47c91fd6e3040b966e0844ae9ad267bb34. Technical status PARTIAL for PO-01, normal PO-02 and GAP-11. G5 pending. Production BLOCKED.

## Relation and results

The pinned MIR dumps in scripts/p2_cases.expected determine the two hand-transcribed programs in scripts/P2Step.lean. Rust verification and run_general succeed on both the unchanged library and a temporary library with one stack observation before each general dispatch. The harness compares their MIR dumps and output, checks the interpreter and asserts exact expected bytes. The observer checks the candidate MIR source digest before inserting its hook.

For each dispatch, reverse the model stack and require exact equality with the captured frame list, including ID, block, instruction, destination and every optional Int or Bool slot. The initial frame is zero with empty slots. The model computes the next frame ID, caller suspension, parameter copy, predicate, checked addition, return transfer and accumulated bytes. The terminal condition requires an empty model stack after exactly the recorded steps. Output is compared at termination only.

| Lean equality | Steps | Observations |
|---|---:|---|
| addReplay | 9 | 2 + 1, scalar return to slot 6, bytes 51 10 |
| nestedReplay | 22 | Both branch outcomes, jump, two nested Unit calls, bytes 51 10 52 10 |

Both closed equalities reduced by reflexivity with no axioms. Five altered certificates failed by reflexivity as required. Removing the jump from block 4 separately preserved addReplay and broke nestedReplay. The old argument control matched 30 snapshots and rejected the swapped argument. All 43 Rust integration tests and the rank checks passed. The saved G4 packet at db00d7e passed revalidation and five controls. No fresh full G4 build was run for these verification scripts. All 853 candidate sources remain bound.

The model covers unary calls and single-digit nonnegative Int output in these two fixtures. The observation hook, serialization and manual mapping remain trusted. Instrumented state equality does not prove uninstrumented state equality. No general simulation, heap/root soundness, exceptional edges, refusal behavior or independent acceptance is established.

## Reproduction

Use the pinned environment from the repository root with a fresh temporary directory in tmp. The three replay commands exited 0. The omitted-edge command must exit 1 at nestedReplay.

~~~bash
python3 -B scripts/p2_steps.py "$tmp/proof"
python3 -B scripts/p2_observe.py
bash scripts/p2_replay.sh "$tmp/rank"
sed 's/\[\.jump 5\]/[]/' "$tmp/proof/Replay.lean" > "$tmp/proof/omitted.lean"
lean "$tmp/proof/omitted.lean"
~~~

The ZIP includes raw observations, generated Lean, negative controls and logs. See the [G4 replay instructions](../db00d7e/README.md) for the pinned manifest and packet.
