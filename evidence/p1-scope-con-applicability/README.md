# SCOPE-CON provider applicability and gate behavior

The owner assigned single-threaded user execution to R1 and user workers and message passing to R8. CON-001-02 retains the conditional provider-worker isolation requirement. The candidate references below describe the default .119 compiler profile. [Recorded allocation](../../conformance/SCOPE_DECISIONS.json) · [Provider assessment](../p1-provider-applicability/README.md)

| Review item | Expected and observed |
|---|---|
| CON-001-01 | The direct worker/message cases and the indirect refusals reported SEM001 before user output. The sequential probe printed `3\n` in both modes with no observed task creation. The separate positive tracing control observed thread creation. All ten observations used for the candidate positive, negative and boundary groups were replayed on the same executable. The unsigned candidate remains PARTIAL. |
| CON-001-02 | The default Cargo graph had no dependencies or active features. The sampled provider import and call were rejected through checking and both project execution paths. The math import passed as a control. This is evidence about those entry points. An enabled provider needs separate isolation observations. |
| AIR-005-A | The bound gate evaluates this criterion as NOT RUN. The provider entry-point probes cover availability. A reviewed provider-call observation is still needed for an applicable enabled mode, or an authorized scope decision for the offline profile. |

The fresh recorded Full Gate binding was reevaluated with the actual atomic gate. It returned exit 2 and 11 evidence-ready criteria. The two NFR-018-R1 criteria remain PARTIAL at the requirement level because they aggregate CON-001-01 and CON-001-02. The original NFR-018-A/B rows are in the R8 candidate scope. SCOPE-CON remains OPEN.

The coverage policy supports individual group exclusions and requires at least one group. The whole-criterion exclusion control was rejected with `coverage policy incomplete`. The current evaluator returns NOT RUN for empty evidence even under a hypothetical approval and aggregates that result with two PASS states as PARTIAL. The blocker policy independently stays incomplete even if both requirement inputs are hypothetically PASS. The hypothetical controls call existing decision functions directly and create no review records.

For the scope decision, establish whether provider workers are absent in the authorized R1 build. If absent, approve either a profile-absence oracle with exact observations or a whole-criterion applicability mechanism in a future authorized gate revision. If enabled, specify the provider and bind the required isolation observations. The applicable decision, reviewed CON-001-01 oracles and SCOPE-CON technical, QA and security attestations are required before closure. [Criterion and policy code](../../conformance/atomic_gate.py#L22) · [Blocker matrix](../../requirements/PRODUCTION_BLOCKERS.md)

From the P1 root run the following with the original expanded fresh Full Gate packet. The independent archive verification command also appears in the log.

```sh
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
cargo build --locked --offline --bin aiplus
python3 -u evidence/p1-scope-con-applicability/replay.py target/debug/aiplus \
  evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate
```

The log records 27 CLI observations plus the tracing control, ten missing-observation controls, 22 atomic-gate unit tests and the verification result for the preserved Full Gate covering `ea50ca4`. [Commands and results](verification.log)
