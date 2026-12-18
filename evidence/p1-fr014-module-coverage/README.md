# FR-014 module resolution and project root coverage

The replay uses the same dotted import and byte-identical module contents for the direct, in-root symbolic link and out-of-root symbolic link cases. A separate fixture keeps the module inside the project and changes the exported function name. Each case runs through `check-project`, `run-project` and `run-project-mir`. [Verification log](verification.log)

| Case | Observed outcome |
|---|---|
| Regular module and symlink to a module inside the project | Semantic check passes. Both executors print `42\n`. |
| Symlink to the same module bytes outside the project | All three commands exit 1 with `MOD002: module outside project or not a file`, empty stdout. |
| In-project module without the requested export | All three commands exit 1 with `MOD006: unknown module export`, empty stdout. |

The FR-014-A trial retains linked execution as positive evidence and proposes missing export as negative and in-root symlink resolution as boundary. The FR-014-B trial retains the existing escape rejection, adds regular resolution as positive, and pairs the two symlink targets as boundary. Both mappings satisfy the protected coverage predicate. Twelve CLI observations, seventeen missing-observation controls and eleven module tests passed. The candidates are unsigned PARTIAL. Technical review and fixture registration remain pending. [Existing identity observations](../p1-mod001-module-identity/README.md) · [Coverage policy](../../conformance/COVERAGE_POLICY.json)

From the P1 worktree, build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr014-module-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
