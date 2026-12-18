# AIR-005 offline dependency coverage trial

The replay ran fifteen project CLI commands in one isolated Linux network namespace. It repeated the nine linked-project and provider availability observations, then ran three commands with a missing local module and the same three commands after restoring it. A separate socket control confirmed that the tracer recorded network syscalls. [Execution log](verification.log)

With `util.aipp` missing, `check-project`, `run-project` and `run-project-mir` all exited 1 with `MOD001: module not found` and empty stdout. Restoring the original file without changing `main.aipp` made the semantic check succeed and both execution paths print `42\n`. None of the fifteen project runs made a network syscall visible to the tracer.

| Criterion | Proposed fixture groups | Trial result |
|---|---|---|
| AIR-005-A | Linked-project success for positive coverage. The two sampled provider entry-point refusals are proposed for negative coverage. | Boundary group remains open. Technical review must decide the applicable provider-disabled profile and the observation needed for the no-provider-call claim. |
| AIR-005-B | Restored dependency as positive. The already-bound `crs:missing` remains negative. Missing/restored pairs across three CLI paths as boundary. | Coverage complete in the local trial. Removing any one of the six new observations made coverage incomplete. |

The candidate evaluation calls the protected coverage predicate with temporary references. Both unsigned trial results are PARTIAL. The archived gate still reported `APPROVAL BLOCKED`, exit 2. The restored case appears in both positive and boundary groups because success is one side of the paired boundary. Review that fixture allocation before registering it. [Coverage rules](../../conformance/atomic_gate.py#L22) · [Provider applicability](../p1-provider-applicability/README.md)

Run from the P1 worktree with unprivileged Linux user and network namespaces and `strace` available. Supply the extracted migration packet's `gate` directory as the final argument.

```sh
RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus
PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-air005-coverage-trial/replay.py target/debug/aiplus /path/to/gate
```
