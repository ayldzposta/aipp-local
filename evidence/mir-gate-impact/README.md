# MIR candidate and historical gate dependencies

The [original candidate gate](../mir-expression-candidate/full-gate.log) stopped at the [VIH baseline](../../verify-local29725119.sh#L43). This review measures how far that dependency extends. Parent P1 `69c1ed0` and candidate `58bcae2` were exported from pinned Git objects. All 55 files in audit-history, 248 in conformance and 200 in formal were identical across the exports. The current branch at `a66b33e` retains the same candidate sources.

## Independent invocation of historical checks

The [impact table](results/impact.tsv) lists the gate line, invocation scope, actual exit codes and terminal diagnostic. Complete subprocess output is in the [parent](results/parent.json) and [candidate](results/candidate.json) files. Each assessment ran through its CLI. For directly referenced modules defining a baseline function, the probe called only that function in a fresh process. The original Full Gate stops at the first failure. The table records separate executions and does not claim that the original gate ran these later steps.

| Scope | Parent passed | Candidate passed | Candidate rejected |
|---|---:|---:|---:|
| Assessment scripts | 33 | 1 | 32 |
| Baseline functions | 25 | 1 | 24 |
| Total | 58 | 2 | 56 |

All 56 failures identify src/mir.rs. Twenty-nine fail at the same [ECR5 predecessor check](../../conformance/ecr5_assessment.py#L40). Later checks in those call chains may have additional dependencies. FNR baseline and ECR4 assessment passed. The test inventory addition is a separate issue for the original candidate packet consumer. All 55 historical gate reports examined bind the parent MIR digest.

## Correspondence evidence

[Reference review](review.log) identifies 24 of 43 partial FCR and FCR2 mappings that cite src/mir.rs. The parent and candidate are byte-identical outside the [statement lowering edit](../../src/mir.rs#L69). All 24 anchors, theorem references and test references remain present. Sixteen mappings use nonunique text anchors. For review, the following locations identify the relevant execution paths more precisely.

| Mappings | Candidate execution path | Limit |
|---|---|---|
| EWR (5) | [lifecycle_event](../../src/mir.rs#L204) appends events to the current trace step. | Other occurrences initialize or inspect the log. |
| MIT (3) | [execute](../../src/mir.rs#L220) records handles from managed slots in each frame. | The terminal record has an empty handle list. |
| FTC and FTS (8) | The [MCB fixture](../../tests/mcb2972587.rs#L5) calls [run_exceptional_trace](../../src/mir.rs#L343) and reaches [general fuel accounting](../../src/mir.rs#L231). | The same decrement text occurs in scalar executors. The fixture builds MIR directly and does not exercise statement lowering. |

The [fresh replay](replay.log) passed 85 Rust tests in eleven suites. Five TSV files were byte-identical to the archived P1 witnesses. Their original bytes remain available in the [P1 packet](../p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/). The replay log records both hashes and each byte comparison. Each of five new JSON reports differs from its P1 counterpart only in the MIR source digest. FTC and FTS checked the same 300,003 rows. MCB used 12 sampled steps and one compressed run in Lean. Four FTC mutation tests passed. The separate [expression replay](../mir-expression-correspondence/README.md) exercises the changed lowering path.

## Decision for independent review

Keep historical checks bound to their original source. For a future candidate gate, review the exact two-file source delta and require explicit dispositions for the 24 affected mappings. Validate each historical archive against its own source snapshot. Require fresh candidate checks with the candidate inventory, including a reviewed replacement for each invalidated binding. Retain the original detector outcomes and require the full release gate before acceptance. No exception, baseline replacement, proof promotion or closure is authorized by this assessment.

## Reproduction

From the candidate checkout, choose an unused directory OUT. The measurement exits 1 when any candidate check fails. Inspect that exit and the full table separately. The replay and review commands can run independently of the historical gate outcome.

```sh
export PYTHONDONTWRITEBYTECODE=1
D=evidence/mir-gate-impact
mkdir "$OUT"
python3 -u "$D/measure.py" "$OUT/results"
bash "$D/replay.sh" "$OUT/fresh" > "$OUT/replay.log" 2>&1
echo exit=$? >> "$OUT/replay.log"
python3 "$D/review.py" "$OUT"
```
