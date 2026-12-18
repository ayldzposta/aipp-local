# Locked dependency removal and restoration offline

The production `tbc2971.py check` command verifies a pinned executable and a generated two-file lock. The same project directory, entry source, lock bytes and compiler binary are used for all four cases in a separate Linux network namespace with only loopback and no IPv4 routes. Only the dependency changes. `strace` follows descendants and records the compiler launch and network-related syscalls. [Locked checker](../../conformance/tbc2971.py) · [Verification log](verification.log)

| `util.aipp` state | Result | Verified compiler launches |
|---|---|---:|
| Correct bytes | Exit 0, `project semantic OK` | 1 |
| Absent | Exit 1, `TBC001` with exact `ENOENT` diagnostic | 0 |
| Contents changed from `42` to `43` | Exit 1, `TBC001: dependency hash mismatch: util.aipp` | 0 |
| Original bytes restored | Exit 0, `project semantic OK` | 1 |

The lock SHA-256 stayed `622fc9bb0ce2d24e9405a97af5a4c47f4316ea49239e38eeea5884c327a6401a`. Neither compiler invocation made a traced network syscall. The Python launcher made failed local AF_UNIX name-service probes in each case. No external network calls were observed. All four integration cases and four existing wrapper tests passed.

This is bounded candidate evidence for AIR-005-B and the later AIR-035-B missing-locked-dependency case. It also supplies distinct correct-hash and changed-hash observations for NFR-020. The checker performs semantic checking on the pinned snapshot. Build reproducibility evidence is recorded separately. Technical review must approve the fixture mapping and applicability. [Existing CRS bindings](../../conformance/CRS_CASES.json) · [Clean release build replay](../p1-ben002-offline-build/README.md)

Build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `python3 -u evidence/p1-locked-dependency-offline/replay.py target/debug/aiplus` from the P1 worktree. The host needs `strace` and unprivileged user and network namespaces.
