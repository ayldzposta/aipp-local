# P1 R1 clause and oracle review

This supplement traces the named SRS families in §43.1 into the R1 review. It preserves the current gate's profile allocation and separates clause-level gaps from the structural result. The bound index has 450 rows covering 50 R1 candidates, 20 cross-profile reviews, 378 future proposals and two R8 candidates. All 17 normative clause IDs in the five §43.1 families below occur in the SRS. None appears as a direct `parent` key in the current R1 atomic RTM. The related rows below are candidate links for review. [SRS §43.1](../conformance/baseline/REQ_v1.0.0-rc.1.md#L2372) · [RTM](../conformance/R1_ATOMIC_RTM.csv) · [Bound evidence](NORMATIVE_TRACEABILITY.csv)

| SRS clause | Suggested existing review links | Clause-level work still needed |
|---|---|---|
| SYN-001 Encoding and identifier policy | FR-001-A/B and source byte oracles | Show LF and CRLF equivalence for the same source. Reject invalid UTF-8 and unsupported identifier forms with exact lexical diagnostics. |
| SYN-002 Core EBNF | FR-001-A/B | Relate each in-scope grammar family to an exact syntax oracle. Preserve profile boundaries for unsupported constructs. |
| SYN-003 Evaluation order and associativity | FR-001, FR-012 | Distinguish parse nesting from runtime operand order. Add independent evidence for chain rejection and left-to-right evaluation. |
| TYP-001 Static nominal types and binding | FR-002, FR-003, FR-004 | Separate identity and invariance, conditional Bool, binding mutability and numeric type range. |
| TYP-002 Explicit signatures and local inference | FR-002, FR-003 | Distinguish default Unit, expected-type propagation, ambiguous inference and explicit signature acceptance. |
| TYP-003 Compile-time specialization | FR-005, FR-008 profile boundary | Confirm the SRS's R1 basic-generics versus R8 full-profile split. Bind concrete specialization and rejected generic bodies to approved fixtures. |
| TYP-004 Option and Result | FR-012, FR-013 | Independently exercise `Some` and `None`, `??` right-side evaluation and Result identity. |
| TYP-005 Literal/context rules | FR-032, NUM-001 and FR-002 | Cover literal defaults, representability and rejected implicit narrowing. Maintain Decimal allocation and exact numeric oracles. |
| TYP-006 List and range bounds | FR-002, FR-016, LIB-006 | Distinguish homogeneous elements, contextual empty list, negative and out-of-range access, and range endpoints. |
| ERR-001 Recoverable error and propagation | FR-013, FR-035 | Cover Ok continuation, Err propagation and mismatched return/Err types. Link the exceptional transfer cases to PO-09. |
| ERR-002 Panic categories | FR-013, FR-035, FR-032-B | Attest exact checked overflow and division failure paths. Keep the MIR lowering rejection distinct from intrinsic runtime overflow. |
| ERR-003 Cleanup order and disposition | FR-035-A/B, ECF | Link normal exit, return, Err, unwind and second-panic abort to distinct production evidence. Exact once-only proof remains open. |
| MEM-001 Tracing collector and roots | FR-015-A/B, ECF | Split live/transitive retention from dead reclaim and bind actual root classes, fallback and approved backend scope to PO-03/04. |
| MEM-002 Value and managed identity | FR-015, FR-035 | Verify scalar/value copy and managed alias identity separately, including failure paths. Bind to PO-09. |
| MEM-003 External resource lifetime | FR-035, FR-040 | Distinguish idempotent close, use after close and explicit cleanup. Review applicable resource API scope and actual AST/MIR outcomes. |
| MEM-004 AI memory separation | AIR-005, security applicability | Verify engine and provider availability in the applicable profile through independent observation. Scope optional or future runtime memory behavior explicitly. |
| EXE-001 Execution equivalence | FR-001, FR-007, FR-015, FR-035, R2 eligibility | Retain AST/general-MIR comparisons as scoped observations. SRS §43.1 puts native AOT in R2; obtain a reviewed profile and equivalence matrix before claiming AOT coverage. |

The parent-ID check is an indexing diagnostic. It identifies the need for direct clause links and reviewed oracles even where a related fixture already exists. The 17 rows do not exhaust the SRS or establish that a clause has no existing evidence. [CTS-001 through CTS-004](../conformance/baseline/REQ_v1.0.0-rc.1.md#L2680)

## P1 allocation decisions for review

1. **Concurrency allocation.** The R1 RTM rows `NFR-018-A/B` retain a displayed release of R1 and a gate scope of `R8_CANDIDATE`. The separate `NFR-018-R1-A/B` rows are `R1_CANDIDATE`. Preserve the owner's R1 single-thread and R8 worker allocation. Ask the technical, QA and security reviewers to attest that the gate and release-facing allocation are consistent and that conditional provider isolation under CON-001-02 is covered for the applicable profile. [R1 RTM](../conformance/R1_ATOMIC_RTM.csv) · [Scope decisions](../conformance/SCOPE_DECISIONS.json) · [Criterion links](../conformance/CRITERION_LINKS.json)
2. **AIR-005.** §43's R1 qualifier is network/provider-disabled interpreter and check. Offline native AOT belongs to the R2 lane. The pinned executable successfully checked and ran the simple source with only `LC_ALL=C` in its process environment. Network and provider-call tracing was NOT RUN. Recommend distinct source, environment, no-network and no-provider oracles using an approved observation method. Keep AIR-005-A NOT RUN at the gate and track AIR-005-B's missing-input diagnostic separately. [SRS AIR-005](../conformance/baseline/REQ_v1.0.0-rc.1.md#L2204) · [CLI dispatch](../src/main.rs#L16) · [Actual observations](../evidence/p1-clause-audit/cli-observations.json)
3. **RTM versus API profile.** §43.1 relates baseline library release milestones to the MVP and the later minimum API table lists four individual R1 entries. Review the late R1 bindings explicitly under §51.1. For LIB-001 recommend approving the documented `print(String)` minimum R1 contract and recording broader scalar output as an observed extension pending its own contract review. In either case existing observable behavior stays a separate implementation question. [Existing API draft](../conformance/STANDARD_LIBRARY.md) · [SRS §51](../conformance/baseline/REQ_v1.0.0-rc.1.md#L2702) · [API probes](../evidence/p1-api-observations/observations.json)
4. **MIR operator scope.** The minimum-Int unary-minus program passed `check` but returned MIR001 at the `mir` lowering entry. Binary subtraction reached the same value in MIR. Preserve both controls in the proposed boundary-review evidence and decide whether prefix minus is required in the approved shared profile before considering a change. [CLI observations](../evidence/p1-clause-audit/cli-observations.json) · [SYN-003](../conformance/baseline/REQ_v1.0.0-rc.1.md#L571)

## First QG-15 atomization proposals

| Existing criterion | Gate fixture evidence | Proposed separation for review |
|---|---|---|
| FR-001-A/B | Positive links include LF, CRLF and an if block. Negative links include missing brace and field separator. | Derive a single paired LF/CRLF AST expectation from an identical source. Review valid syntax and single exact rejection oracles separately. |
| FR-015-A | Mixes reachable cycle preservation and unreachable cycle reclaim in the same criterion. | Record retention and reclaim as separate observed predicates on an independently specified starting graph and root set. Supplement runtime-path coverage under each approved collection mode. |
| FR-015-B | Links stale/foreign host handles and a forged MIR handle. | Keep host/verifier misuse checks and safe source unconstructibility separate. Add or identify source-level evidence with an approved invalid-construction oracle. |
| FR-035-A/B | Finite normal-return and panic LIFO evidence. | Keep dispatch order, occurrence count and terminal classification separately observable per exit path. Add exact disposition under double panic alongside the outstanding proofs. |
| CON-001-01/02 | Worker/message identifiers are rejected in both current execution paths. Provider isolation has no registered evidence links. | Separate single-thread behavior from unsupported API rejection and conditionally applicable provider isolation. Require evidence for the enabled-provider boundary. |

These proposals refine the review checklist for existing obligations. The accepted RTM, candidate state and approval rules are unchanged in the evidence used here. [Current criteria](../conformance/ACCEPTANCE_CRITERIA.json) · [Current links](../conformance/CRITERION_LINKS.json) · [FCA proof obligation matrix](PRODUCTION_PO_CLOSURE.md)
