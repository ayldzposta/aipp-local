# FR-003-A inference and FR-004-A assignment coverage trial

The replay evaluates the migration gate, then runs the two registered positive sources and five candidate sources against the same local CLI binary. It checks exact output, diagnostic spans and exit codes in interpreter and MIR modes. [Verification log](verification.log)

| Criterion | Negative candidate | Boundary candidate |
|---|---|---|
| FR-003-A | Reading an inferred `Int` into an explicitly declared `Bool` is rejected with `SEM003` at the use. | An unannotated binding holds `9223372036854775807` and can initialize an annotated `Int` with the same value. |
| FR-004-A | A `String` assignment to the existing `Int` variable is rejected with `SEM003` at the assigned value. | Assigning to a shadowing variable prints `4\n1\n`. Assigning from an inner block without a shadowing declaration updates the outer variable and prints `2\n`. |

Both proposed mappings satisfy the protected coverage predicate in memory. Removing any observation makes its mapping incomplete. Fourteen CLI outcomes, fourteen removal controls and twenty Rust tests passed. Both unsigned candidate results are PARTIAL; the migration gate returned `APPROVAL BLOCKED`, exit 2. The existing negative criteria FR-003-B and FR-004-B cover ambiguous `none` and immutable reassignment separately. [Criterion definitions](../../conformance/ACCEPTANCE_CRITERIA.json) · [Coverage rules](../../conformance/COVERAGE_POLICY.json)

Technical review must approve the inference and scope examples before fixture registration. Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr003-fr004-binding-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
