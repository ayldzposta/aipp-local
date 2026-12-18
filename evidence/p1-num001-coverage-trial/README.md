# P1 NUM-001 candidate coverage trial

The replay evaluates the archived migration evidence with the current protected gate and repeats three Decimal CLI replays against one pinned local binary. It then calls the protected coverage predicate with temporary additions to the four NUM-001 policies. Existing cases retain their recorded status. New observations come from the successful replay. The trial does not register fixture IDs or produce a new acceptance binding. [RC-01 crosswalk](../p1-rc01-crosswalk/README.md) · [Coverage rules](../../conformance/atomic_gate.py#L22)

| Criterion | Candidate additions | Coverage test | Remaining decision |
|---|---|---|---|
| NUM-001-01 | Positive and negative signed quotients just below the subnormal midpoint, both in the boundary group | Incomplete | Select a rejection specific to the rounding criterion or approve a different applicability rule. |
| NUM-001-02 | Smallest normal, smallest subnormal and largest finite literals, in the boundary group | Incomplete | Select the range rejection stage and exact diagnostics. `1e6145d` gave `RUN002` during interpretation and `MIR001` during lowering. A preceding print and an untaken branch expose the stage difference. |
| NUM-001-03 | Underflow to zero and nonzero subnormal rounding in the positive group | Complete in trial, unsigned PARTIAL | Approve the positive fixtures and bind their exact oracles. |
| NUM-001-04 | Fractional Decimal × Int product in the positive group and both signed Int endpoints in the boundary group | Complete in trial, unsigned PARTIAL | Approve the mixed-product fixtures and review the finite representation evidence for NaN and Infinity exclusion. |

All 46 CLI outcomes matched the replay expectations. Removing any one of the ten new observations for NUM-001-03 or NUM-001-04 made its trial coverage incomplete. The archived gate returned `APPROVAL BLOCKED`, exit 2. [Execution log](verification.log) · [Finite representation evidence](../p1-decimal-representation/README.md)

From the P1 worktree, use Rust 1.75.0 to build `cargo build --locked --offline --bin aiplus`. Pass the resulting binary and the extracted migration packet's `gate` directory to `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-num001-coverage-trial/replay.py`.
