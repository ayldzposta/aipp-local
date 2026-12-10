# P1 review packet

P1 remains IN PROGRESS. This packet proposes decisions for review against the bound .119-Fix1 source and the independently accepted FCA. No criterion, ADR, production blocker or release approval has been promoted. [P1 charter and intake](P1_R1_SCOPE_REVIEW.md) · [FCA traceability](../requirements/NORMATIVE_TRACEABILITY.csv)

## R1 applicability and exact oracles

| Review item | Proposed disposition and exact observed distinction | Remaining approval or evidence |
|---|---|---|
| RC-01 and FR-032-A/B | Apply the existing owner allocation of primitive Decimal to R1 and the extended library to R8. Both execution paths print `3.5\n` for `1.25d + 2.25d`, which is numerically equal to the draft's 3.50. Split numeric equality from a rendering requirement. The zero-division probe returns exit 1, empty stdout and `RUN002` in both paths. | Review whether the fixture observes numeric value or serialized spelling and which diagnostic and termination behavior characterize the draft's panic requirement. Review NUM-001-01 through -04 for boundaries, ties and range checks. |
| SCOPE-CON and CON-001 | Apply existing owner allocation of single-thread user execution to R1 and worker/message passing to R8. Both paths reject the registered `worker()` fixture with `SEM001` and empty stdout. `send(1)` showed the same result. | Make the rejection oracle explicit for user APIs. These cases establish identifier rejection for the tested forms. Confirm managed heap isolation and any provider-worker applicability independently. |
| R1-SCOPE and AIR-005-A | Review offline compiler behavior as a separate, observable contract. Propose a deterministic source compile/run with the applicable AI-disabled profile plus independently observed absence of provider invocations. | A successful offline Rust build measures building the AI++ implementation. Product fixture, provider boundary and exact negative oracle remain pending. |
| QG-15 | Keep the recorded 50 R1 candidates and 20 cross-profile reviews as the current review inventory. Use the 380 remaining scope-review rows as a disposition queue. Review applicability against actual SRS clauses and keep separate exact output, diagnostics, failure atomicity and review requirements. | R1 allocation beyond this initial slice and independent acceptance of oracles remain open. |

[Scope decisions](../conformance/SCOPE_DECISIONS.json) · [Criteria](../conformance/ACCEPTANCE_CRITERIA.json) · [Coverage groups](../conformance/COVERAGE_POLICY.json) · [Observed signals](../evidence/p1-api-observations/observations.json)

## QG-10 API candidates

The CLI was built with `cargo build --locked --offline --bin aiplus` using Rust 1.75.0. The six registered fixtures matched in each of `run` and `run-mir`. Candidate probes below use the same binary and record exact exit codes, stdout and diagnostics with source snippets. They remain outside the gate mapping.

| Criterion | Review proposal | Exact candidate oracles and limitations |
|---|---|---|
| LIB-001 | Reconcile the documented `print(String)` signature with the wider scalar type set accepted by the semantic checker. Define the public API surface before promoting the contract. | Empty string produces a newline. Int 42 produces `42\n`. A list argument is rejected with `SEM003`, missing argument with `SEM007`. Discuss whether output sink failure requires a separate fixture for `RUN005`. |
| LIB-006 | Keep the list-element count and generic input as the draft. Review `len` as an existing alias separately if the R1 API includes it. | Two-element list produces `2\n`. The registered typed empty-list fixture produces `0\n`. `length("ab")` returns `SEM003`; `len` on String exercises a different contract. |
| LIB-007 | Specify UTF-8 byte count. Review Unicode scalar count in `len` separately. | Empty input produces `0\n`, the mixed string `aé🙂` produces `7\n`, and the Integer input returns `SEM003`. |
| LIB-008 | Use checked signed Int absolute value. Review input construction and intrinsic overflow as separate cases. | Zero produces `0\n`, String input is rejected with `SEM003`. Constructed via binary subtraction, the minimum Int is observable on both paths and `abs` then returns `RUN002`. The unary-minus construction alone returns `MIR001` in MIR before `abs`, with a control that reproduces the rejection without calling `abs`. Track this construct coverage question under the approved scope. |

Candidate type rejections and overflow emit exit 1 with empty stdout. Reviewers should retain the exact span and message observations when deciding oracle tolerances. [API drafts](../conformance/STANDARD_LIBRARY.md) · [Semantic checker](../src/semantic.rs#L72) · [Interpreter builtins](../src/runtime.rs#L62) · [MIR operations](../src/mir.rs#L267) · [Complete observation records](../evidence/p1-api-observations/observations.json)

## Individual ADR review dispositions

Proposed dispositions below retain a candidate direction or defer a decision. Risk roles are proposed reviewers, with assignment pending. The SRS and signed-approval gate define final acceptance.

| ADR | Proposed disposition and rationale | Alternative or unresolved evidence | Proposed risk role |
|---|---|---|---|
| ADR-001 | Retain the non-moving tracing GC candidate and freeze. The current root and lifetime design depends on it. | ARC or ownership are recorded alternatives. POC-GC-01 and production root/collection refinement are still required. | Runtime and formal verification |
| ADR-002 | Retain nominal typing, local inference and monomorphization as candidate scope. | Compare type erasure and quantify code growth and compile cost with POC-TYP-01. | Type-system engineering |
| ADR-003 | Retain the Result, panic and defer design direction. Exact cleanup semantics are important to the R1 contract. | Exception alternatives remain documented. CT-ERR-01 and the concrete ECF chain through P6 need closure. | Runtime and formal verification |
| ADR-004 | Review the AI generation separation and deterministic locked build as an R1 applicability decision. | Product build with AI-disabled controls and evidence of call absence still need a reviewed AIR-005-A fixture. | Build and release |
| ADR-005 | Defer FFI and unsafe boundary approval until the supported profile and CT-SAFE-01 are agreed. | Restricting the initial profile and enabling an explicit unsafe boundary have different evidence requirements. | Security |
| ADR-006 | Retain a bounded static analysis and runtime assertion candidate subject to the approved profile. | Compare static rejection and runtime residual checks. Verify crash, work and memory limits and exact CT-CTR-01 outcomes. | Compiler verification |
| ADR-007 | Review offline and fallback rules with the R1 contract. | Specify offline success and deterministic refusal separately and identify whether any fallback is in scope. | Product and build |
| ADR-008 | Defer provider operation approval until profile and budget boundaries are audited. | Distinguish disabled provider access from governed optional access with budget and availability tests. | Security and AI integration |
| ADR-009 | Prioritize review of R1 applicability and release allocation. | Resolve RC-01, SCOPE-CON and AIR-005-A details plus section-level coverage before binding a release profile. | Product and QA |
| ADR-010 | Defer resolver and compatibility acceptance pending isolated reproducibility and version-policy evidence. | Review fixed local resolution and broader compatibility behavior against the approved profile. | Toolchain and release |
| ADR-011 | Defer performance acceptance until prospective gate and protocol agree. | Resolve descriptive versus gated P99 and the empty PERF requirement binding. Require calibrated results and approved Loop MIR scope. | Performance and QA |
| ADR-012 | Review the single-thread R1 versus R8 worker boundary under SCOPE-CON. | User API rejection is observed. Provider-worker isolation and managed-heap separation still need scoped evidence. | Security and runtime |

[Candidate ADR text](../conformance/baseline/REQ_v1.0.0-rc.1.md#L1902) · [SRS review requirements](../conformance/baseline/REQ_v1.0.0-rc.1.md#L2669) · [FCA assessment](FCA29725120.md) · [R1 approval checklist](R1_APPROVAL_CHECKLIST.md)

## Review outcome still needed

The first reviewer decisions are the public `print` signature, the numeric-versus-rendered Decimal oracle, concurrency boundary applicability and assignment of ADR risk owners. Release applicability beyond the initial slice, independent evidence reviews and signed atomic gate bindings remain open. Source semantics and gate fixtures were examined in the existing entry points. The recorded CLI probes carry no normative promotion.
