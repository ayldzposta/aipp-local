# MIR verification and the proposed P2 program boundary

The P1 probe ran three scalar programs through `mir::lower`, `mir::verify` and `PreparedMir::run_general` using Rust 1.75.0. All three were verified and returned exactly `3\n`, matching both the source interpreter and the diagnostic trace, which ended in `Finished`. The two proposed exclusions therefore require an additional static precondition for the proof slice. Ordinary MIR verification and successful execution both admit these examples. [Verifier](../../src/mir.rs#L91) · [General executor](../../src/mir.rs#L163) · [Results](verification.log)

| Program | Trace witness | Proposed boundary |
|---|---|---|
| Nonrecursive `up(2)` | No site or active entry repeated in this run | Positive control |
| One-iteration `while` | Frame 0 revisited block 1, instruction 0 | Excluded by acyclic control flow |
| Terminating `down(true)` | Frames 1 and 2 were active with the same entry at block 1, instruction 0 | Excluded by nonrecursive calls |

These three executions establish the observed distinction. Absence of repeated sites in a single execution provides no static guarantee. The draft checkpoint should review control-flow cycles within reachable function bodies and recursion across reachable direct-call entries as separate checks. How to define reachability and bind the corresponding evidence remains open. [P2 decision draft](../../docs/P2_NARROW_SCOPE_DECISION.md)

Run `bash evidence/p1-scalar-admission-observation/replay.sh` from the P1 worktree. The log records the base commit and commands. The existing MIR, CTR, CPR and TCR suites passed 43 tests. The latest recorded Full Gate covers unchanged protected sources at `ea50ca4`. This package is candidate P1 evidence for the pending P2 decision.
