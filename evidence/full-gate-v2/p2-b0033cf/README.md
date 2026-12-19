# P2 scalar feasibility checkpoint

Baseline .119-Fix1, branch formal/p2-scalar-transition. The structural replay at 76829b5 and state observation at b0033cf both exited 0. The logs include tool versions, build commands and child exits. The production source inventory and historical evidence are unchanged. G4 is the existing MIR candidate run at db00d7e, rechecked on this branch. No separate production approval or P2 acceptance was issued.

Run from the clean worktree with the pinned tools.

~~~bash
bash scripts/p2_replay.sh "$fresh"
python3 -B scripts/p2_observe.py
~~~

The Rust filter first verifies MIR. It admits Int and Bool slots, scalar constants, copy, print, addition and direct calls with jump, branch and return terminators. An edge goes to each possible successor or callee entry, including untaken edges. The filter excludes cycles even in unreachable blocks. Its structural result does not establish arithmetic bounds, fuel, call depth or normal termination.

Lean proves that a strictly decreasing natural rank on every emitted edge excludes every nonempty path to its own starting point. The call, branch and nested Unit examples instantiate this theorem without axioms. Graph extraction from Rust remains trusted. The terminating loop, terminating recursion, untaken cycle, subtraction and invalid MIR controls were rejected. All 43 MIR, CTR, CPR and TCR tests passed.

The unchanged general executor and a temporary copy with one read-only observation at the execution loop ran the same four P1 programs. The probe checks output and return transfers. Its stdout matched across builds. The extra observation records frame order, identity, program position, destination and all slots before each step. Thirty snapshots matched explicit expectations. Swapping the unused callee argument at entry while retaining the caller produced a mismatch. The ordinary trace alone still cannot detect that swap.

This is partial evidence for PO-01, normal PO-02 and GAP-11. Production state correspondence remains open because these snapshots come from a distinct build. Next bind the branch, checked addition and nested Unit snapshots to a transition relation and justify the observation projection. No universal Rust proof, closure or normative change follows from these samples.
