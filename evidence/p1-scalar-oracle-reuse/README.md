# Existing scalar oracles for the P2 scope decision

The P1 probe reuses three current Rust entry points, `independent_exceptional::audit`, `semantic_correspondence::audit` and `tac_check`. It lowers the same small program with each Bool input. The program exercises nested Int returns, in-range addition and a Unit call. The production trace supplies the observed execution. The separate oracle reads the verified MIR and computes its own branch choices and output. [Independent oracle](../../src/independent_exceptional.rs#L83) · [Transfer check](../../src/semantic_correspondence.rs#L507)

| Input | Verified observation |
|---|---|
| True | `11\n9\n`, 19 projected steps and two checked return transfers |
| False | `22\n9\n`, 19 projected steps and two checked return transfers |

All three checks accepted both executions. The independent audit rejected the other branch's output for each. The existing interpreter computes values internally. Its public step result exposes the selected position and the control projection. The production trace gives transfer evidence at the return boundary. Neither observation supplies a full dump of production scalar slots at every step. Review how slot state will be bound before making a per-step refinement claim. [Public step record](../../src/independent_exceptional.rs#L13) · [Production trace record](../../src/exceptional_machine.rs#L280) · [P2 decision draft](../../docs/P2_NARROW_SCOPE_DECISION.md)

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-scalar-oracle-reuse/replay.py`. The log includes both controls and 25 existing CTR, CPR and TCR tests. This is P1 feasibility evidence for possible oracle reuse. [Commands and results](verification.log)
