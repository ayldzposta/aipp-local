# Scalar arithmetic failure and unwind replay

AI++ .119-Fix1 candidate on formal/p2-arithmetic-errors. The model and regression run are at 09c003a. The additional theorem and final exceptional replay are at 0c52227. No production source or historical evidence changed.

## Model and relation

Scalar.checked uses mathematical integers with signed 64-bit bounds. Division truncates toward zero. Division and remainder reject both a zero divisor and the minimum integer paired with -1. Rust reports RUN002 for all these faults. The model classifies the cause from the operands. The cause is an expectation checked by the replay, not an extra diagnostic field reported by Rust.

Scalar.noNormalStep proves for every model program and state that a recognized arithmetic failure excludes a normal step from that state. It does not claim every stuck state is an arithmetic failure. The separate arithmetic projection preserves BinaryAt operand order and source offsets and rejects missing spans. The Rust and Python projections must agree.

The interpreter, PreparedMir::run_general and run_exceptional_trace must report equal diagnostics including message, half-open byte span and code. The exceptional trace must end in Unhandled without a return transfer. Both builds must agree on projection, diagnostic and output. A temporary source copy records pre-dispatch stacks and frames immediately before removal. The model checks the instruction pointer increment, unchanged destination, caller order and slots, and the exact output prefix. It admits no cleanup registrations or handlers. Production observation equivalence and general unwind completeness remain open.

## Reproduction

From the clean checkout with pinned tools and a fresh temporary directory in tmp, run

~~~bash
python3 -B scripts/p2_errors.py "$tmp/verified"
python3 -B scripts/test_p2_projection.py -v
python3 -B scripts/p2_steps.py "$tmp/normal" --increment 41 --increment 65535
python3 -B scripts/p2_observe.py
bash scripts/p2_replay.sh "$tmp/rank"
~~~

The packet contains generated Lean, raw events, diagnostics, negative controls and logs. coverage.json records per-program observations. The prior technical G4 packet at db00d7e was revalidated with 853 source hashes and five gate controls. No fresh G4 build was run. PO-01, PO-02 and GAP-11 remain open. G5 pending, production BLOCKED.

## Verified results

All replay commands exited 0. Fifteen exceptional programs covered 131 dispatch states and 19 frame removals. Cases include both overflow directions for addition, subtraction and multiplication, minimum divided by -1 and its remainder, zero divisors, first fault, untaken fault, signed intermediate results and two nested failures. The 15 closed equalities and the general exclusion theorem used no axioms. Seven mutations failed at reflexivity as required, covering cause, code, span, output, frame identity, spurious destination write and a safe input incorrectly labeled as overflow.

All 18 normal replays retained the prior 244 states and identical program dumps. Eight normal negative controls, six projection tests, the argument exchange check, rank checks and 43 Rust tests passed.
