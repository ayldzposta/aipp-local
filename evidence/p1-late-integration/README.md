# P1 late integration checkpoint

Ten evidence replays cover nested cleanup, three local module areas, source encoding, generic invariance, two contextual inference areas, backend boundaries, and Optional/Result typing. The initial run records 108 exact CLI observations on one Rust 1.75.0 binary and 84 passing tests across nine targeted integration suites. An expected rejection counts as a successful oracle check. In particular, the known MIR001 cases remain recorded backend boundaries.

The previous Full Gate packet matches its recorded verification summary. The initial run also verified 72 preceding P1 manifests. The signed-intake preflight still reports 11 evidence-ready criteria and zero signed approvals on the existing migration binding. The replay does not register the candidate observations in the gate.

Reproduce using `bash evidence/p1-late-integration/replay.sh` from the P1 worktree. Verify the expanded Full Gate packet separately before starting if it is unavailable.
