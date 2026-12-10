# P1 TYP-003 core specialization evidence

Source clauses are TYP-003 and §43.1 of the SRS candidate. Section 43.1 places core specialization in R1 and the full FR-008 profile, including interface constraints, in R8. The effective gate has no separately identified TYP-003 criterion. FR-005-A and FR-005-B are related function criteria. FR-008-A and FR-008-B cover overlapping behaviors in the R8 proposal.

| TYP-003 obligation | Candidate evidence | Limit |
| --- | --- | --- |
| Distinct concrete specializations | `concrete` reports Int and String instances and reuses the Int instance. Interpreter and MIR outputs are identical. | One function, two concrete types, and one repeated call. |
| Generic body type checking | `unused-invalid-body` produces SEM003 before either execution path can print. | One unsupported binary operation in an uncalled function. |
| Reject unbounded specialization growth | `growing-specialization` produces GEN001 before execution. | One growing List instantiation chain. The diagnostic comes from the specialization budget. |
| Generic ABI and concrete C-compatible wrapper | Open. | No ABI or wrapper verification in this replay. |

The Rust tests in `tests/specialize.rs`, `tests/ir.rs`, and `tests/mir.rs` supply supporting planner, typed IR, and MIR observations. This P1 proposal supplies candidate fixture links. Adding these links to the normative gate and accepting the R1 scope still require review. The replay records twelve CLI observations and leaves the signed gate state pending.

Run the CLI replay from the repository root using `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` followed by `python3 evidence/p1-typ003/replay.py target/debug/aiplus`.
