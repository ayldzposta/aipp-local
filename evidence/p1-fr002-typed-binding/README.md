# FR-002-A typed Int initializer and upper literal boundary

The production typed HIR records `Int` for the initializer in the registered `let x: Int = 1` fixture. Verified MIR contains the corresponding `Int(1)` constant in an Int slot. Both execution paths complete without output. This directly observes the type required by FR-002-A in addition to the registered semantic success result. [Registered source](../../conformance/source/type_ok.aipp) · [Verification log](verification.log)

| Boundary input | Verified outcome |
|---|---|
| `9223372036854775807` | Typed HIR and MIR agree on `Int`. The interpreter and general MIR print `9223372036854775807\n`. |
| `9223372036854775808` | Parsing succeeds. Semantic analysis, the interpreter entry and MIR lowering reject the full literal at bytes `20..39` with `SEM010: integer literal out of range`. The interpreter emits no output. |

The temporary FR-002-A policy keeps `source:type_ok` as positive, uses the out-of-range literal as negative, and pairs both limits in the boundary group. All three removal controls made that candidate coverage incomplete. The unsigned candidate remains PARTIAL. Technical review must approve using the Int range pair for the explicit binding criterion. FR-002-B retains its separate wrong-type fixture. [Coverage rules](../../conformance/COVERAGE_POLICY.json)

The probe and 20 existing Rust tests passed. The archived gate returned exit 2. From the P1 worktree, run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr002-typed-binding/replay.py /path/to/migration-packet/gate`.
