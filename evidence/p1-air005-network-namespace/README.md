# AIR-005-A linked-project replay in an isolated network namespace

The pinned default binary ran in a new Linux network namespace with only the loopback interface and no IPv4 routes. The runner used an unprivileged user namespace and gave the traced commands a minimal environment containing `LC_ALL=C`. `strace` followed descendants and captured network syscalls. The separate socket control recorded `socket(AF_INET, …)`. [Verification log](verification.log)

| Source | `check-project` | `run-project` and `run-project-mir` |
|---|---|---|
| Existing two-file project importing `util` | Exit 0, `project semantic OK` | Exit 0, `42\n` |
| Exploratory `std.ai` import | Exit 1, `MOD001`, empty stdout | Same |
| Exploratory `ai("test")` call | Exit 1, `SEM001`, empty stdout | Same |

All nine project runs had empty network traces. The linked-project case is candidate AIR-005-A evidence for the default build. The two refusals add supporting availability evidence for the SCOPE-CON profile decision. The experiment observes network syscalls and the selected CLI behavior. An in-process provider call would require separate instrumentation. CON-001-02 worker isolation and the signed gate mapping remain open. [Provider applicability](../p1-provider-applicability/README.md) · [R1 scope review](../../docs/P1_R1_SCOPE_REVIEW.md)

Run from the P1 worktree with Linux user and network namespaces enabled and `strace` available.

```sh
RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus
python3 -u evidence/p1-air005-network-namespace/replay.py target/debug/aiplus
```
