# AI++ project status

| Field | Status |
|---|---|
| Accepted release baseline | `0.1.29.7.2.5.119-Fix1` PRP |
| Baseline commit | `9bec66887555cf2b536c910904c1181c0298b27e` |
| Active branch | `verification/gc-offsets-replay` from `da771c5` |
| Local candidate | `4515335` lowers discarded expressions through existing MIR expression handling. No release or scope promotion. |
| Approved objective | [Full Gate v2 and technical work on existing GAPs, POs and blockers](docs/FULL_GATE_V2_DECISION.md) |
| Migration and .120 FCA | Independently ACCEPTED_SCOPED. The owner's conditional P1 authorization is active. |
| P1 technical dossier | Independently ACCEPTED_SCOPED for dossier commit `ab38ae1`, recorded at `9323bec` |
| P1 closure | Independent acceptance deferred to final production review. Open scope decisions remain tracked below. |
| Migration Full Gate | Recorded exit 0, with 852 source hashes, 15 Phase A bindings and 303 manifest entries verified |
| Fresh P1 Full Gate replay | PASS, exit 0, against protected source at `ea50ca4`. Verified 303 manifest entries, 852 source hashes, 298 functional checks, and 780 tests per Rust configuration. The fresh atomic gate remains BLOCKED at exit 2. See the [fresh Full Gate report](evidence/p1-full-gate.fMvNkx7g/README.md). |
| Historical PRP audits and replays | 148 public and 169 extended axiom-free records, 4,202 production and 4,458 historical cases |
| Fresh P1 regression | 780 Rust tests, 3 PRP Python tests, 169 extended Lean axiom records, and source, evidence, and freeze integrity checks passed. See the [regression package](evidence/p1-regression-refresh/README.md). |
| Current bound R1 gate | Exit 2, APPROVAL BLOCKED. 450 requirement rows, 56 criteria, 11 evidence-ready, zero signed approvals. |
| P1 candidate observations | 322 same-binary functional outcomes in the technical dossier. The coverage trial reached 15 evidence-ready criteria of 56. Later scope evidence is listed in the addendum. |
| Selected later scope trials | 15 additional criteria had complete candidate group structures in separate local trials. The recorded gate still has 11 evidence-ready criteria and zero signed approvals. See the [coverage checkpoint](evidence/p1-coverage-checkpoint/README.md). |
| Closure and promotion | 0/12 GAPs, 0/12 production POs, 0/10 blockers and zero normative promotions |
| GC Freeze and Feature Freeze | ACTIVE |
| Universal Rust proof | OPEN |
| Production approval | BLOCKED |

## Full Gate v2

[Technical replay](evidence/full-gate-v2/db00d7e/README.md) PASS at db00d7e. Historical and candidate inventories were checked separately. G5 remains pending.

Authorized on 2026-12-19. Preserve P1 as the historical input and assess the MIR candidate separately. Independent review is deferred to P9. Technical work proceeds without intermediate signature requirements. No production closure or release approval is implied.

## P2 technical checkpoint

[Structural admission and observed frames](evidence/full-gate-v2/p2-b0033cf/README.md) are PARTIAL for PO-01, normal PO-02 and GAP-11. Three Lean graph certificates and 43 Rust tests passed. All 30 observed frame snapshots matched in a temporary build. Production state correspondence remains OPEN.

[Bounded transition replay](evidence/full-gate-v2/p2-a4a43d4/README.md) at a4a43d4 checked 31 pre-dispatch stacks and final bytes with two axiom-free Lean equalities. Six negative controls rejected.

[Automatic projection](evidence/full-gate-v2/p2-b7ac36e/README.md) at b7ac36e replaces both handwritten programs. Typed MIR and independent dump projections agreed across eight blocks. Two replay and two migration equalities are axiom-free.

[Generated scalar scenarios](evidence/full-gate-v2/p2-7c9fac3/README.md) at 7c9fac3 checked 18 programs, 56 blocks and 244 states with automatic trace boundaries. Eight malformed certificates were rejected.

[Arithmetic fault replay](evidence/full-gate-v2/p2-0c52227/README.md) verified 15 unhandled RUN002 executions, 131 dispatch states, 19 frame removals and a general Lean exclusion theorem. PO-01, PO-02 and GAP-11 remain partial.

[Cleanup and double-fault replay](evidence/full-gate-v2/p2-e577268/README.md) verified eight general Lean properties and twelve fixture pairs. All 42 registrations were accounted for. The 576 resource runs ended with zero open files and shared states. G4 passed at 7b6e170, rechecked after the dedicated e577268 proofs and probes. Universal production refinement remains OPEN.

[Interrupted return](evidence/full-gate-v2/p2-662b1a5/README.md) verified six general Lean results, 16 replays and one paired observation. Thirteen interrupted returns preserved their destinations. Three successful controls transferred the snapshot once. Fresh G4 passed at 5d47aa0 and was revalidated after the 662b1a5 proof extensions.

[Interrupted Result propagation](evidence/full-gate-v2/p2-e51b1dd/README.md) verified 11 cancelled Err paths, two successful propagations and three Ok controls. The interpreter signals and MIR replay matched. Fresh G4 passed at 5ac63e5 and was revalidated after e51b1dd.

[Prior transfer authentication](evidence/full-gate-v2/tac-4fe6fcf/README.md) at 3d2c7cd verified all 16 TAC traces including innerPanic, innerLate and innerDouble. Only the three previous Unsupported decisions changed. Technical G4 passed at 4fe6fcf with 789 tests per mode and 854 source hashes. Production remains BLOCKED.

[Overwrite and pruning](evidence/full-gate-v2/overwrite-0ab2642/README.md) at 0ab2642 passed eight axiom-free model proofs and 24 observed equalities. Six malformed equalities were rejected. G4 passed with 789 tests per mode. The prior TAC rejection control remains unchanged.

[Exceptional TAC and graph closure](evidence/full-gate-v2/graph-fe014a3/README.md) passed G4 at fe014a3 with 790 tests per mode. The additional harness at 067dc69 verified 24 nested graphs, 24 overwrite traces and unchanged Result and Return replays. Use tac_check_history for exceptional overwrites with independently reconstructed collections. Legacy tac_check retains its restricted contract.

[Pressure, temporary roots and rollback](evidence/full-gate-v2/pressure-d875f42/README.md) passed G4 at d875f42 with 790 tests per mode. Successful retries now require consistent byte and ownership records. The supplementary replay at 5deb866 verified 24 MIR cases, six isolated allocator cases, 180 axiom-free records and ten rejected Lean controls. Production remains BLOCKED.

[Same-instruction GC composition](evidence/full-gate-v2/dual-32751a6/README.md) at 32751a6 verified 30 dual collections and 18 periodic-only controls with 311 axiom-free entries. Full Gate v2 passed with 790 tests per mode. Production remains BLOCKED.

[Suspended frames and pending returns](evidence/full-gate-v2/frames-c17cffc/README.md) at c17cffc verified 18 dual-GC cases and six periodic-only controls with 42 post-collection checks and 202 axiom-free records. Technical G4 passed with 790 tests per mode. Production remains BLOCKED.

[Mixed return and Result propagation](evidence/full-gate-v2/mixed-2b2bce1/README.md) at 2b2bce1 verified 24 consecutive collections and eight exact-fit controls. The observer checked 56 post-event states. The corrected positive inventory has 294 axiom-free records. Technical G4 passed with 790 tests per mode. Production remains BLOCKED.

[Mixed cleanup interruption](evidence/full-gate-v2/interrupt-5118306/README.md) at 5118306 verified 16 single faults and 40 double faults after a committed list allocation. The inventory has 211 axiom-free records. All ten negative Lean controls were rejected and technical G4 passed with 790 tests per mode. Production remains BLOCKED.

[Repeated GC during unwind](evidence/full-gate-v2/unwind-cf4171f/README.md) at cf4171f verified 64 periodic and 16 pressure scans in 32 executions with 144 suspended outer entries. Both builds passed. Lean checked 140 axiom-free records and rejected five controls. Technical G4 passed with 790 tests per mode. Independent acceptance remains pending and production remains BLOCKED.

[Failed unwind retries](evidence/full-gate-v2/retry-37719fa/README.md) at 37719fa verified 32 RUN004 failures with 72 suspended outer entries. Both builds checked 24 retained lists and eight empty slots. Lean checked 141 axiom-free records and rejected seven controls. Technical G4 passed with 790 tests per mode. Production remains BLOCKED and independent acceptance is pending.

[Combined unwind collections](evidence/full-gate-v2/combined-31b8f1d/README.md) at 31b8f1d verified 32 failed list allocations at dispatch 256 with both scans on the same instruction. All 72 suspended entries per phase survived through rollback. Lean checked 142 axiom-free records and rejected eight controls. Technical G4 passed with 790 tests per mode. Production remains BLOCKED and independent acceptance is pending.

[Exact-fit unwind allocation](evidence/full-gate-v2/fit-cd37442/README.md) at cd37442 verified eight periodic-only successes and eight one-byte-short controls. The successful attempts preserved 12 suspended exits. Lean checked 87 axiom-free records and rejected six controls. Technical G4 passed with 790 tests per mode. Production remains BLOCKED and independent acceptance is pending. TAC alone accepted a forged final byte count. The resource ledger rejected it.

[Joint allocation audit](evidence/full-gate-v2/joint-96a41e5/README.md) at 96a41e5 applied TAC, byte accounting and ownership checks under one budget to 201 histories with 1386 allocations and 20 scalar controls. All 1407 altered histories were rejected. Technical G4 passed with 790 tests per mode. The verification harness closes the observed byte-count gap for those histories. Standalone production TAC is unchanged. Production remains BLOCKED and independent acceptance is pending.

[Independent MIR cost audit](evidence/full-gate-v2/cost-ad451b2/README.md) at ad451b2 rejected all 43 coordinated edits accepted by the previous composition, including five with unchanged byte totals. The shared replay checked 1386 allocations over 201 histories and rejected 1608 edits. Technical G4 passed with 790 tests per mode. Production remains BLOCKED and independent acceptance is pending. PO-01, PO-02, PO-09 and GAP-11 remain open.

[Capacity failure cost replay](evidence/full-gate-v2/failure-cost-a45beee/README.md) at a45beee checked 164 RUN004 executions including eight repeats, 1223 prior allocations, 148 periodic and 165 pressure collections. All 1475 corruptions were rejected. The initial retry replay exposed order-dependent PRC budget usage. The joint verifier now charges all final candidate headers in the disposable build. Production PRC remains unchanged. The ten supplemental suites and technical G4 passed. Independent acceptance is pending. PO-01, PO-02, PO-09 and GAP-11 remain open.

[Coordinated allocation balances across GC](evidence/full-gate-v2/gc-balance-6125335/README.md) at 6125335 rejected all 2334 coordinated edits after the byte and token audits accepted them. Across 307 executions, 1998 edits targeted retained objects, 220 targeted objects reclaimed by periodic GC and 116 by pressure GC. In 158 cases an earlier collection had preserved the object. Two axiom-free Lean laws establish the effect on the live ledger and distinguish histories with equal final totals. Technical G4 and ten supplemental suites passed. PO-01, PO-02, PO-09 and GAP-11 remain open. Independent acceptance is pending and production is BLOCKED.

[Offsetting MIR charges](evidence/full-gate-v2/gc-offsets-da771c5/README.md) at da771c5 identified 224 pairs. The first split occurred at 72 periodic and 92 pressure scans. In 60 cases the totals stayed equal after the second commit. The new Lean law is axiom-free. Ten supplemental suites passed. Technical G4 passed on retry after an initial cargo_test timeout. GAP-11, PO-01, PO-02 and PO-09 remain open. Production remains BLOCKED. Next test multiple simultaneous offsets and ambiguous pairings.

## Pending dependencies
The [owner decision form](docs/P1_OWNER_DECISIONS.md) records eight pending topics, including narrow P2 scope, the R1 API and provider profiles, parser and output-error boundaries, and PERF applicability. The [critical path decision record](evidence/p1-critical-path-decisions/README.md) links scope decisions to downstream production obligations.

| Work | Verified evidence | Dependency |
|---|---|---|
| Signed review of already-bound criteria | The [local export](evidence/p1-first-review-export/README.md) packages the 11 targets, 33 assignments and [reviewer briefs](docs/P1_FIRST_REVIEWER_BRIEFS.md). The [return check](evidence/p1-review-return/README.md) reports verified and missing role statements against the exact migration binding. | Authorized independent Ed25519 registry with a verified pin and matching technical, QA and security statements. |
| RC-01 and SCOPE-CON | Owner scope allocations are recorded. The [RC-01 crosswalk](evidence/p1-rc01-crosswalk/README.md) records the six criteria, eleven empty bound coverage groups and candidate review actions. The [divisor boundary](evidence/p1-decimal-divisor-boundary/README.md) compares zero with the least positive subnormal for FR-032-B. The [Decimal matrix](evidence/p1-decimal-rounding-matrix/README.md) matched the numeric reference in 28 bounded observations. The [Decimal type boundary](evidence/p1-decimal-type-boundary/README.md) adds 20 NUM-001-04 candidate observations. The [finite representation assessment](evidence/p1-decimal-representation/README.md) exercises the public Rust constructor boundary. NFR-018 R1 rows are evidence-ready at criterion level. CON-001-01 lacks bound positive and boundary groups. CON-001-02 has no bound evidence. The [default-profile applicability assessment](evidence/p1-provider-applicability/README.md) records nine project CLI observations. A bounded [thread observation](evidence/p1-con001-thread-observation/README.md) and [rejection boundary probes](evidence/p1-con001-boundary/README.md) are available for CON-001-01 review. The [candidate coverage trial](evidence/p1-con001-coverage-trial/README.md) validated the proposed three-group structure. | Technical dispositions, CON-001-02 applicability decision and reviewed support fixtures. |
| QG-10 API scope | LIB-001 has owner approval for the minimum signature. LIB-006/007/008 have proposed contracts and oracles. The LIB-008 literal sample fails MIR lowering. | Approve the remaining contracts and required call forms before gate mapping or an authorized compiler correction. |
| QG-11, QG-15 and R1-SCOPE | P1 dossier records the [twelve ADR decision inputs](evidence/p1-adr-decision-inputs/README.md), the [QG-11 binding assessment](evidence/p1-qg11-adr-binding/README.md), a [PERF threshold reproduction](evidence/p1-perf-threshold-exactness/README.md), and bounded language, proof, safety and performance assessments. The [QG-15 oracle probes](evidence/p1-qg15-atomic-oracles/README.md) separate LF/CRLF AST equivalence, rejection, cycle retention and reclaim. The [SYN-003 replay](evidence/p1-syn003-evaluation-order/README.md) records twelve evaluation-order observations. The [Optional and Result replay](evidence/p1-option-result-oracles/README.md) supplies twelve TYP-004 and ERR-001 observations. The [TYP-006 replay](evidence/p1-typ006-list-range/README.md) records matching index behavior and a separate MIR iteration boundary. The [TYP-005 replay](evidence/p1-typ005-integer-boundaries/README.md) records checked integer agreement and a contextual Byte MIR discrepancy. | Review the applicable ADRs, clause allocations and prospective PERF criteria. |
| P2 | The [narrow scope decision draft](docs/P2_NARROW_SCOPE_DECISION.md) proposes normal scalar calls and returns as the first feasibility checkpoint. The [call-depth replay](evidence/p1-scalar-call-depth-boundary/README.md) records the refusal and diagnostic span difference for later scope review. | Technical review, owner scope disposition and separate P2 start authorization. |

## Local MIR candidate

The [reference path review](evidence/mir-reference-paths/README.md) traces 24 partial mappings to candidate functions and 11 exact Rust tests across nine suites. Rust 1.75.0 static call checks and all 11 tests passed. Three alternative function controls were rejected. The 16 ambiguous references excluded 22 distinct source lines. Reproduce with `python3 -B evidence/mir-reference-paths/check.py "$OUT"` using a new output file. Independent review of these supplementary references and the candidate verification baseline remains pending.

The [historical gate impact review](evidence/mir-gate-impact/README.md) compared 58 independently invoked prerequisites. Parent 69c1ed0 passed all 58. Candidate 58bcae2 passed two and failed 56 on the historical MIR digest, including 29 at ECR5. The assessment covers 24 affected partial mappings. Fresh runs passed 85 Rust tests and five scoped Lean checks with identical witness bytes. Verification of these observations is available via `python3 -B evidence/mir-gate-impact/review.py evidence/mir-gate-impact`. Review the 24 mappings and the candidate baseline before any gate migration. No historical checks or source pins changed.

The [offline review](evidence/mir-expression-review/README.md) reproduced candidate 58bcae2 from a clean local checkout. Both evidence manifests, 62 members, 67 tracked differences, six rejection controls, the blocked atomic report and both 4,202-row Rust witnesses were verified. Run `python3 -B evidence/mir-expression-review/verify.py "$ACCEPTED_ARCHIVE"` with the accepted .119 ZIP. Independent review of the candidate baseline remains pending. The historical Full Gate remains blocked.

The [candidate correspondence review](evidence/mir-expression-correspondence/README.md) at de80de7 checked all 15 Phase A inputs, 148 public records and 4,202 exact model rows on each of two candidate execution paths using the same inputs. Six altered witnesses were rejected. The unchanged P1 parent separately passed the original 4,458 historical replay and 169-record extended audit. Candidate Full Gate remains blocked by the historical source binding. Recheck with `python3 evidence/mir-expression-correspondence/review.py "$BASE" evidence/mir-expression-correspondence` where BASE points to the clean 69c1ed0 parent. No closure or promotion.

[Candidate evidence](evidence/mir-expression-candidate/README.md) records 785 passing Rust tests per configuration across all five builds, 298 functional checks, 78 matching CLI observations and 45 matching parser observations. The candidate atomic gate validated 853 sources and remains APPROVAL BLOCKED at exit 2. CTR Fix1 and freeze verification passed. The 12 original discrepancies and three parser parity failures no longer reproduce on the candidate. The accepted P1 checkout remains separate.

The historical Full Gate and PRP binding checks fail on the new src/mir.rs hash. The previous gate packet cannot bind the added test file. The source inventory changed from 852 to 853 entries. No exception or historical binding changed. Obtain a reviewed candidate verification baseline before any acceptance claim. Reproduce the behavioral comparison with `bash evidence/p1-mir-expression-statements/verify.sh`. Production approval remains BLOCKED.

## Historical P1 recovery actions

The following observations and pending actions describe the P1 parent at 69c1ed0. Use the candidate section above for the current expression statement status.

The [MIR feasibility replay](evidence/p1-mir-discard-feasibility/README.md) matched 65 in-memory variants across five builds and rejected ten negative controls. The unmodified production comparison still fails on twelve expressions. Reproduce with `bash evidence/p1-mir-expression-statements/verify.sh`. A separate correction decision is pending for discarded expressions already supported as binding initializers.

The [cleanup pressure replay](evidence/p1-mir-cleanup-pressure/README.md) passed 20 exact-fit and one-byte-short cases, ten missing-survivor controls and 27 Rust tests. The last padding text and deferred list survived each observed pressure event. Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-mir-cleanup-pressure/replay.py`. Review the pending expression statement scope before changing protected MIR sources.

The [discarded list replay](evidence/p1-mir-discarded-roots/README.md) passed 15 periodic collection observations, 15 missing-survivor controls and 20 Rust tests. The twelve MIR discrepancies remain open. Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-mir-discarded-roots/replay.py`. A separate authorized candidate would need to exercise bare lists directly before any equivalence claim.

The [expression statement assessment](evidence/p1-mir-expression-statements/README.md) records 12 MIR discrepancies across 26 programs, including two untaken branches. All 57 existing Rust tests passed. Replay with `bash evidence/p1-mir-expression-statements/verify.sh` (exit 1). Owner authorization for a separate correction package is pending. Preserve the original parser failure and the R1 scope decision boundary.

The [NFR-019 replay](evidence/p1-nfr019-parser-replay/README.md) matched 33 rejection outcomes, seven isolated controls and 39 Rust tests. Execution parity FAIL for bare integer statements at depths 0, 1 and 62. Reproduce with `bash evidence/p1-nfr019-parser-replay/verify.sh` (exit 1). Review MIR scope before a protected source correction. NFR-019-B still requires an approved classifier binding.

The [FR-040 observability replay](evidence/p1-fr040-observability/README.md) reproduced identical output for a missing file and the registered closed read. State markers distinguish the paths in both modes. All 16 CLI outcomes and 17 Rust tests matched. Reproduce with `bash evidence/p1-fr040-observability/verify.sh`. Review the required error observable before binding new fixtures.

The [FR-032-A and B replay](evidence/p1-fr032-bound-coverage/README.md) retained all six bound references. Both local candidates remain unsigned PARTIAL after 20 CLI observations, 36 coverage controls and 19 Rust tests passed. Reproduce with `bash evidence/p1-fr032-bound-coverage/verify.sh`.

The [FR-018-B lexical rejection replay](evidence/p1-fr018-lexical-rejection/README.md) passed 28 CLI observations, two coverage controls and 22 Rust tests. Portable packet verification passed. The criterion remains unsigned PARTIAL. Reproduce with `bash evidence/p1-fr018-lexical-rejection/verify.sh`. Signed review remains deferred.
The [FR-018-A UTF-8 trial](evidence/p1-fr018-utf8-coverage/README.md) confirms the registered two-byte example, exact rejection after corrupting its continuation byte, and the one-to-four-byte width boundaries. Six CLI outcomes, six removal controls and 22 Rust tests passed. The local mapping remains unsigned PARTIAL.

The [FR-016 index coverage trial](evidence/p1-fr016-index-coverage/README.md) verifies the exact singleton fixtures, adjacent and empty boundaries, and cleanup after index panic. Both local mappings remain unsigned PARTIAL. Eighteen CLI outcomes, sixteen removal controls and twenty-eight Rust tests passed.

The [FR-015-B lifetime trial](evidence/p1-fr015-handle-coverage/README.md) verifies valid source alias behavior and refusal of an edge update using a retired handle on both collector backends. Four candidate observations, six removal controls and 18 Rust test executions passed. The local mapping remains unsigned PARTIAL.

The [FR-014 module boundary trial](evidence/p1-fr014-module-coverage/README.md) compares the same module bytes reached through in-root and out-of-root symlinks, and checks a missing export separately. Both candidate mappings are unsigned PARTIAL. Twelve CLI outcomes, seventeen removal controls and eleven Rust tests passed.

The [FR-013 Result coverage trial](evidence/p1-fr013-result-coverage/README.md) verifies nested Ok continuation and Err propagation. Both candidate mappings are unsigned PARTIAL. FR-013-B still needs an approved oracle for the returned Err under the applicable profile. Twelve CLI outcomes, twelve removal controls and twenty Rust tests passed.

The [FR-012-A exact fallback trial](evidence/p1-fr012-coalesce-coverage/README.md) verifies the required `3` result directly, plus type rejection and the evaluated versus skipped fallback. Its complete local mapping is unsigned PARTIAL. Ten CLI outcomes, eight removal controls and twenty Rust tests passed.

The [FR-005-A call coverage trial](evidence/p1-fr005-call-coverage/README.md) verifies registered scalar calls, exact arity refusal and matching diagnostics at the checked addition boundary. The unsigned candidate mapping is PARTIAL. Ten CLI observations, ten removal controls and twenty Rust tests passed.

The [FR-007-A nominal coverage trial](evidence/p1-fr007-nominal-coverage/README.md) confirms field output and enum type directly in HIR and MIR, including a payloadless boundary and a wrong-nominal rejection. The local mapping is unsigned PARTIAL; four removal controls and 19 Rust tests passed.

The [FR-003-A and FR-004-A binding replay](evidence/p1-fr003-fr004-binding-coverage/README.md) adds two complete local candidate mappings for inference and mutable assignment. Fourteen CLI outcomes, fourteen removal controls and twenty Rust tests passed. Both mappings require technical review and remain unsigned PARTIAL.

The [FR-002-A typed binding replay](evidence/p1-fr002-typed-binding/README.md) observes Int directly in typed HIR and verified MIR for the registered initializer, and checks an adjacent upper literal pair. The local coverage trial is complete and unsigned PARTIAL. The three removal controls and 20 Rust tests passed.

The [NFR-020 candidate coverage trial](evidence/p1-nfr020-coverage-trial/README.md) verifies the four offline locked-dependency outcomes and completes both proposed group mappings in memory. Six missing-observation controls and 22 existing gate tests passed. Fixture registration and signed review remain open.

The [locked dependency replay](evidence/p1-locked-dependency-offline/README.md) verifies correct, missing, modified and restored states under the same pinned lock and network isolation. The negative cases launch no compiler and the restored state passes. Four wrapper tests passed. AIR-005-B and NFR-020 fixture decisions remain pending.

The [BEN-002 isolated build replay](evidence/p1-ben002-offline-build/README.md) produced two byte-identical release binaries from separate source roots, empty Cargo homes and clean target directories. Both network traces showed only local Unix socket-pair activity. The candidate recipe and later-profile mapping remain pending review.

The [PERF requirement binding replay](evidence/p1-perf-requirement-binding/README.md) checks 16 BEN-001 and BEN-002 rows against the verified gate and finds no active R1 criterion among them. The PERF requirement list is empty; the owner form records the scope decision required before calibrated measurement and gate binding.

The [FR-035 output failure and file cleanup replay](evidence/p1-fr035-output-file-cleanup/README.md) distinguishes explicit deferred close from descriptor release at executor return. Both execution paths release the descriptor in the fixture. Only the interpreter emits the cleanup markers after RUN005. Four execution cases and 21 existing tests passed.

The [LIB-001 cleanup replay](evidence/p1-lib001-cleanup-output/README.md) observes different interpreter and MIR cleanup behavior after a one-shot writer failure. The owner form records both policy choices for `RUN005`, output bytes and deferred actions. Four sink cases and 17 existing tests passed.

The [QG-10 scope coverage trial](evidence/p1-qg10-scope-coverage/README.md) verified 34 CLI outcomes and 30 missing-observation controls for the four candidate fixture sets. Substituting the literal `abs(-3)` or the registered `42` sample into the LIB-008 exact-result group leaves it incomplete. The owner scope decision and independent review remain pending.

The [QG-10 intrinsic name replay](evidence/p1-qg10-name-binding/README.md) verifies 48 CLI outcomes for declaration rejection, legal local names and non-callable local bindings. The owner form records the standalone and linked diagnostic boundary for technical review.

The [allocation pressure replay](evidence/p1-fr015-pressure-roots/README.md) checks adjacent production MIR byte budgets on the default and arena collectors. The prospective child survives the actual pressure collection, and removal of the temporary-root observation is rejected. Twenty existing tests passed. PO-03 and PO-04 remain open.

The [cleanup collection replay](evidence/p1-fr015-cleanup-safepoint/README.md) observed a real periodic MIR collection during a suspended return in all five Full Gate configurations. Caller and return roots survived and the missing-return-root control was rejected. This is bounded candidate evidence for FR-015-A and PO-03.

The [SYN-002 list boundary replay](evidence/p1-syn002-list-boundaries/README.md) records 48 CLI outcomes and a grammar discrepancy for empty enums. The EBNF permits an omitted variant list and the parser requires a variant. The owner form records the two choices for resolving the clause and its fixture.

The [SYN-003 coalescing replay](evidence/p1-syn003-coalesce-associativity/README.md) verifies right-associative parse structure, left-to-right short-circuit effects and exact rejection spans for explicit left grouping. Three executions, three semantic controls and 24 existing tests passed. The candidate clause mapping remains open under QG-15.

The [QG-11 candidate binding trial](evidence/p1-qg11-decision-binding/README.md) verified the twelve pending review records and bound newer evidence to seven ADRs in a local digest trial. The 23 input-change controls passed. Individual dispositions, named risk owners and approval of an eventual gate binding remain open.

The [offline build profile replay](evidence/p1-offline-build-profile/README.md) verified the five Full Gate Cargo graphs and 45 linked CLI outcomes in isolated network namespaces. The owner form records the proposed executable and feature boundary for AIR-005-A and the separate technical disposition for CON-001-02.

The [AIR-005 offline dependency trial](evidence/p1-air005-coverage-trial/README.md) verifies 15 CLI outcomes with zero observed network syscalls. The missing/restored dependency pair completes candidate AIR-005-B coverage and AIR-005-A retains an open boundary group. Both local trial results are unsigned PARTIAL.

The [isolated network replay](evidence/p1-air005-network-namespace/README.md) supplies nine AIR-005-A and SCOPE-CON candidate observations from linked CLI entry points. The existing two-file project succeeded and the two sampled provider forms were rejected with zero network syscalls in every project run. The R1 profile and provider-call observation still need technical disposition.

The [Decimal literal stage replay](evidence/p1-decimal-literal-stage/README.md) locates rejection after semantic checking in both direct and linked CLI paths. All 32 outcomes matched. The owner decision form records the proposed common pre-execution rule for the NUM-001-02 negative fixture.

The [NUM-001 coverage trial](evidence/p1-num001-coverage-trial/README.md) replayed 46 CLI outcomes against the recorded migration binding. Candidate groups for NUM-001-03 and NUM-001-04 satisfy the local coverage predicate. NUM-001-01 and NUM-001-02 still need a negative fixture decision. All four trial results are unsigned PARTIAL.

The [Decimal single-rounding replay](evidence/p1-decimal-single-rounding/README.md) supplies a candidate NUM-001-01 and FR-032-B boundary that distinguishes single from double rounding in both CLI modes. Twelve CLI outcomes and 14 existing Rust tests passed.

The [QG-10 project library replay](evidence/p1-qg10-project-library/README.md) distinguishes bare intrinsic names, rejected qualified spellings and prefix-minus lowering through actual project CLI entry points.

The [scalar oracle reuse replay](evidence/p1-scalar-oracle-reuse/README.md) verifies two branch choices, projected steps and exact returns with existing independent Rust checks. Full per-step production scalar slot evidence remains a decision input for P2.

The [P2 program boundary replay](evidence/p1-scalar-admission-observation/README.md) confirms that ordinary MIR verification accepts both a terminating loop and terminating recursion. The draft records separate static preconditions for the proposed slice. The replay and 43 existing Rust tests passed.

The [scalar call argument replay](evidence/p1-scalar-argument-visibility/README.md) shows that different unused Int arguments produce identical diagnostic traces. The draft now requires a justified binding at `Inst::Invoke`. Four execution cases and 25 existing Rust tests passed.

The [nested Unit return replay](evidence/p1-scalar-unit-return/README.md) checks four destination-free calls and caller resumptions through verified MIR. It supports review of the proposed normal-return P2 scope.

The [R1 clause crosswalk](evidence/p1-r1-clause-crosswalk/README.md) validates review links for 17 SRS clauses against the recorded gate. Seven distinct related criterion rows are evidence-ready. No direct clause parent exists for these IDs, and the proposed links need scope and oracle approval.

The [TYP-003 project specialization replay](evidence/p1-typ003-project-specialization/README.md) verifies separate imported generic identities, deduplication and rejection of an unused invalid body. The R1-SCOPE decision still needs an approved direct TYP-003 criterion mapping.

The [individual ADR review input](evidence/p1-adr-review-packet/README.md) collects ADR-001 through ADR-012 from the existing P1 proposals and binds the cited files by SHA-256. All twelve individual decisions remain pending. QG-11 still needs named risk owners, independent review and an approved gate binding.

The [FR-015-A collector replay](evidence/p1-fr015-collector-scope/README.md) checks bridge-rooted cycle retention and unrelated cycle reclamation in all five existing build configurations. FR-015-A is evidence-ready in the unsigned gate. QG-15 still needs approved runtime scope and the FR-001-A decision.

The [FR-001 CLI coverage replay](evidence/p1-fr001-cli-coverage/README.md) separates parse success at EOF, missing-brace rejection and a type error using the real CLI. The QG-15 decision still needs review of the proposed FR-001-A boundary and its separation from FR-001-B.

The [Loop MIR workload replay](evidence/p1-perf-loop-mir-scope/README.md) verifies the historical 1,000-iteration and paired 4,000-iteration workloads through the current CLI, prepared executor and paired runner. PERF review must specify the workload and whether its timed path includes repeated MIR verification.

The [SCOPE-CON applicability replay](evidence/p1-scope-con-applicability/README.md) puts all ten CON-001-01 candidate observations on one executable and verifies the gate's CON-001-02 limit. The current gate rejects exclusion of all coverage groups. Technical review must decide the authorized provider profile and how its applicability is established before SCOPE-CON can close.

The [LIB-001 output replay](evidence/p1-lib001-output-boundary/README.md) verifies UTF-8 output, short writes, exact partial prefixes and a closed CLI pipe. QG-10 review still needs the required output failure diagnostic and partial output policy.

The [RC-01 Decimal oracle trial](evidence/p1-rc01-decimal-oracles/README.md) verifies candidate FR-032-A/B groups and reproduces a NUM-001-02 difference. An out-of-range literal is evaluated by the interpreter and rejected during MIR lowering. Technical review must approve the required rejection stage, diagnostic and candidate group applicability before gate registration.

The [scalar branch and return observation](evidence/p1-scalar-branch-observation/README.md) checks both Bool outcomes and their caller-slot transfers through verified MIR. The P2 scope decision still needs a source for predicate values and per-step scalar initialization. The [roadmap](FINAL_ROADMAP.md) records the independent FCA dependency on P6 exact transfers for ECF technical readiness.

The [FR-035 coverage trial](evidence/p1-fr035-coverage-trial/README.md) verifies candidate cleanup mappings and records the pending negative-fixture applicability decision.
The [error payload probe](evidence/p1-error-payload-observation/README.md) records the exact strings at verified MIR error edges for FR-013-B and FR-040-B.
The [late criterion crosswalk](evidence/p1-late-criterion-crosswalk/README.md) traces twelve criterion IDs to exact observations and remaining review decisions.
The [Rune and String boundary replay](evidence/p1-rune-string-boundary/README.md) documents accepted Unicode text and the unresolved Rune type and API scope.
The [VAL-05 CLI grant replay](evidence/p1-val05-cli-grant-boundary/README.md) records paired grant and per-read byte limit checks on ordinary files.
The [PERF runner preflight](evidence/p1-perf-runner-functional-preflight/README.md) verifies all eight workload outputs and single and batch runner replies.
The [PERF host preflight](evidence/p1-perf-host-prerequisites/README.md) records selected CPU telemetry and the current thermal admission checks without a timed workload.
The [PERF point-estimate trial](evidence/p1-perf-point-estimate-policy/README.md) isolates a prospective observed-limit decision independently of confidence interval arithmetic.
The [late P1 integration replay](evidence/p1-late-integration/README.md) combines ten recent replays and nine targeted Rust integration suites.
The [TYP-004 type boundary replay](evidence/p1-typ004-option-result-types/README.md) checks both Optional and Result conversion directions and coalescing operand types.
The [RSS-13 gate verdict comparison](evidence/p1-rss13-gate-verdicts/README.md) checks ten isolated controls against current producer and source-runner logic.
The [MIR cardinality probe](evidence/p1-rss13-mir-cardinality/README.md) isolates adjacent verifier and preparation limits for slots, blocks, and instructions.
The [BEN-002 cross-root build replay](evidence/p1-ben002-cross-root-build/README.md) records the default path difference and matching normalized release outputs.
The [PERF bootstrap engine matrix](evidence/p1-perf-boundary-engine-matrix/README.md) checks the threshold arithmetic candidate on 108 synthetic paired cases.
The [MIR failure boundary probe](evidence/p1-mir-failure-trace-scope/README.md) distinguishes terminal language panic traces from writer, fuel and call-depth failure prefixes.
The [prepared MIR trace scope probe](evidence/p1-prepared-mir-trace-scope/README.md) compares three execution paths on five fixtures and documents the limits of P2 input evidence.
The [EXE-001 backend boundary replay](evidence/p1-exe001-backend-boundary/README.md) separates current MIR scope decisions from native AOT equivalence.
The [TYP-002 contextual inference replay](evidence/p1-typ002-contextual-inference/README.md) checks expected types for generic enum, record, and empty list expressions.
The [TYP-002 recursive signature replay](evidence/p1-typ002-recursive-signatures/README.md) records the observed default Unit behavior and the remaining scope decision.
The [TYP-001 generic compatibility replay](evidence/p1-typ001-generic-invariance/README.md) checks three paired generic binding and argument cases.
The [SYN-001 source bytes replay](evidence/p1-syn001-source-bytes/README.md) checks line endings, UTF-8 and identifier diagnostics in both CLI modes.
The [project import budget replay](evidence/p1-mod001-project-budgets/README.md) records three adjacent boundaries for MOD-001 and RSS-13.
The [MOD-001 canonical identity replay](evidence/p1-mod001-module-identity/README.md) verifies one shared discovery entry across three local import graphs.
The [MOD-001 replay](evidence/p1-mod001-project-cli/README.md) checks local import success and exact linker refusals in both project CLI modes.
The [FR-035 nested cleanup replay](evidence/p1-fr035-nested-cleanup/README.md) checks five control flow outcomes across two call frames.
The [FR-040 descriptor probe](evidence/p1-fr040-file-descriptor/README.md) confirms Linux descriptor release and checks exact resource-library read errors.
The [RSS-13 crash classification trial](evidence/p1-rss13-crash-oracles/README.md) separates exact compiler diagnostics from abnormal subprocess outcomes.
The [six-criterion coverage review](evidence/p1-six-criterion-coverage-review/README.md) maps available evidence and remaining fixture decisions for FR-035, FR-040 and NFR-019.
The [RSS-13 parser replay](evidence/p1-rss13-parser-boundary/README.md) records exact nesting-limit diagnostics and per-process memory observations. The [specialization replay](evidence/p1-rss13-specialization-boundary/README.md) verifies adjacent depth and instance-count limits.
The [static type replay](evidence/p1-static-type-oracles/README.md) checks TYP-001 and TYP-002 in both execution modes.
The [MEM-002 replay](evidence/p1-mem002-copy-semantics/README.md) records scalar copy, list rebinding and persistent operations. PO-09 correspondence remains open.
The [ERR-003 replay](evidence/p1-err003-cleanup-oracles/README.md) records five cleanup and exit paths through the interpreter and MIR.
Reviewer recruitment is deferred by the project owner. Local P1 evidence work continues without changing the independent acceptance requirement. The [MEM-003 replay](evidence/p1-mem003-resource-oracles/README.md) checks resource lifetime in both CLI modes.
Use the [first review batch](evidence/p1-first-review-batch/README.md) to assign the three roles and identify exactly which evidence to review.

The [portable signed intake](evidence/p1-portable-review-intake/README.md) accepts a relocated copy of the migration packet. Its exact binding and eleven evidence-ready criteria were verified. The fresh Full Gate packet has a separate binding and matches the migration packet on criterion outcomes and open blockers.

Use the [portable Full Gate verifier](evidence/p1-portable-full-gate/README.md) to validate the fresh packet and its 852 protected source hashes from the original ZIPs on another checkout.

The [archive review intake](evidence/p1-archive-review-intake/README.md) accepts the original migration ZIP for the first signed review batch. It checks the recorded archive hash and uses the same atomic gate and migration binding as the directory intake.

Run from the P1 worktree after receiving independently provided review material.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-portable-review-intake/check.py \
  --evidence /path/to/migration-packet/gate \
  --registry /path/to/reviewers.json \
  --registry-pin VERIFIED_SHA256 \
  --approvals /path/to/signed-approvals.json
```

Verify the FCA acceptance manifest against its historical snapshot at `263a0a024aa83b32ed0849a144cf1df0a14c1a9c`. That snapshot contains the original state document bound by the manifest. The active branch carries this later checkpoint.

[Independent FCA review](evidence/p1-start/INDEPENDENT_FCA_REVIEW.md) · [P1 technical decision](evidence/p1-independent-review/DECISION.md) · [P1 review addendum](evidence/p1-review-addendum/README.md) · [Attestation matrix](evidence/p1-attestation-matrix/README.md) · [Roadmap](FINAL_ROADMAP.md)
