# P1 FR-035 candidate fixture coverage

The existing policy lacks negative and boundary coverage for FR-035-A and boundary coverage for FR-035-B. The trial reuses the captured Full Gate results and runs six candidate observations on the current Rust 1.75.0 build.

| Criterion | Candidate group | Verified observable |
| --- | --- | --- |
| FR-035-A | Boundary | Returning across two frames prints 2, 1, 4, 3, then the return value 5. |
| FR-035-A | Negative | A return from inside a defer block receives SEM006 at 27..35 with empty stdout. |
| FR-035-B | Boundary | A single panic crosses two frames, prints 2, 1, 4, 3 and reports RUN006. |

Both candidate mappings satisfy the existing coverage function in memory. Removing any of the six new observations makes its mapping incomplete. The unsigned criterion states are PARTIAL. The FR-035-A negative proposal covers a prohibited return from cleanup and requires an applicability decision for the normal-return ordering criterion. The double-panic outcome remains separately documented in the nested cleanup evidence.

The trial supplies candidate observations for review. Gate registration, signed acceptance and the ECF production proof remain open.

Run the probe with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-fr035-coverage-trial/replay.py target/debug/aiplus` from the P1 worktree.
