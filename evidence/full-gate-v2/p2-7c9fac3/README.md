# Generated scalar MIR scenarios

AI++ .119-Fix1 candidate on formal/p2-generated-scenarios at 7c9fac38f5189b454770a303518c3b2f382fca2a. Technical evidence for PO-01, normal PO-02 and GAP-11.

The probe brackets each instrumented run_general call with its case name. The replay requires complete, ordered, nonempty groups and derives each trace length from its own group. The unmodified build and the observed build must agree on program dumps, projections and output. Each case also compares the interpreter and expected bytes. The original two program dumps and 31 state rows matched the previous b7ac36e packet after removing boundary markers.

The generator varies nonnegative additions through the largest successful signed 64-bit result, both Boolean branch outcomes, silent and printing Unit returns, and repeated calls through chains of one, two and four functions. The Lean print model computes up to 19 decimal digits. The largest observed stack had five frames including main. Additional increment inputs are deduplicated and checked for range.

## Replay

From the clean checkout with the pinned toolchains and a fresh temporary directory in tmp, run

~~~bash
python3 -B scripts/test_p2_projection.py -v
python3 -B scripts/p2_steps.py "$tmp/proof" --increment 41 --increment 65535
python3 -B scripts/p2_observe.py
bash scripts/p2_replay.sh "$tmp/rank"
~~~

All four commands exited 0. The default suite contains 16 programs. The recorded run includes two extra inputs. Across 18 programs the projections covered 56 blocks and Lean checked 244 pre-dispatch states, successful termination and final bytes in 18 closed axiom-free equalities. Eight malformed certificates failed at reflexivity, including a truncated silent execution and an incorrect decimal result. Six projection and boundary tests passed. Prior argument checks and 43 Rust integration tests passed. The ZIP contains certificates, raw observations and logs. coverage.json lists per-case counts.

The saved db00d7e G4 packet was revalidated with 853 sources and five controls. No fresh full G4 build was run for these verification scripts. The tests retain the earlier temporary observation hook and unary scalar projection. They establish bounded agreement only. Overflow errors, general exceptional edges, managed roots and universal refinement remain open. No closure, normative change or production approval.
