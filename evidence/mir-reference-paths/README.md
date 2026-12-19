# Candidate MIR correspondence reference review

The [24 partial mappings](paths.json) identify Lean declaration lines, original test anchors, test entry points, static calls to run_exceptional_trace, and candidate operation locations. Each row retains PARTIAL_MAPPING. The [gate impact assessment](../mir-gate-impact/README.md) records why historical whole-file bindings remain invalid for the candidate.

## Verification

Run from the candidate branch with Rust 1.75.0 installed. OUT must be a new file outside the recorded packet.

```sh
python3 -B evidence/mir-reference-paths/check.py "$OUT"
cmp "$OUT" evidence/mir-reference-paths/paths.json
```

The [checker](check.py) uses rustc textual MIR from the library and nine test crates. It verifies named call sites and separately runs each distinct test with an exact filter. The [first run](run.log) checked the original routes. The [final run](checked.log) also checked alternate functions and unique operation text. All 11 exact tests passed. The review uses the pinned compiler format. It does not measure dynamic branch coverage or prove that Rust execution refines a Lean theorem.

| Group | Resolved candidate operation | Negative control |
|---|---|---|
| EWR, five mappings | [lifecycle_event](../../src/mir.rs#L205) pushes a RuntimeLifecycleEvent. | trace_terminal initializes a record and fails the push check. |
| MIT, three mappings | [execute](../../src/mir.rs#L220) captures the active frame handles. The test export_identity_witness calls run, which calls both the trace entry and the referenced audit helper. | trace_terminal has an empty handle list. |
| FTC and FTS, eight mappings | The closure starting at [line 222](../../src/mir.rs#L222) in the general executor decrements [fuel](../../src/mir.rs#L231). | scalar_execute also decrements fuel but fails the general closure check. |
| RTR, PLR, PRB, MIO, ECFR and TCR, eight mappings | [run_exceptional_trace](../../src/mir.rs#L343) invokes [execute](../../src/mir.rs#L210) with profiling disabled. | The source anchor for each of these eight mappings already has one occurrence. |

The 16 ambiguous mappings collectively excluded 22 distinct alternative lines. The candidate source hash and the Lean and test hashes are checked against the candidate inventory. The original whole-file checks are preserved. These locations supplement the historical mappings for review only. No approval, exception or scope change is recorded.
