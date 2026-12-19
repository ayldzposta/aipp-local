# Reproduce the MIR candidate review offline

From this repository on the fix branch, supply the original accepted evidence ZIP. The verifier needs the local Git objects, Python 3.9 or later, tar, Bash and Rust 1.75.0. No network, existing target directory, second worktree or reviewer credentials are required.

```sh
python3 -B evidence/mir-expression-review/verify.py /path/to/aiplus-evidence-29725119.zip
python3 -B evidence/mir-expression-review/controls.py
```

The [verifier](verify.py) checks P1 commit `69c1ed0bf3ed2da537991595547f4d0a5b94d03a` and candidate `58bcae2b38dfe95baf5f3bfe180eaa44eff151f9`. It exports the parent and checks out the candidate in a disposable local clone. Both commits must already be trusted by the reviewer. The script executes the pinned project build and tests. Local digest checks provide integrity evidence only.

## Results

The [final execution](verified.log) verified both manifests and all 62 listed files. The exact 67-file difference consists of 62 evidence files, two manifests, PROJECT_NOW.MD, src/mir.rs and tests/mir_expression_statements.rs. Source inventories were 852 and 853. The historical packet matched its accepted archive. Candidate atomic evaluation reproduced the entire recorded JSON report at exit 2. CTR Fix1 validated the blocked report. GC freeze and feature isolation passed.

The clean build passed the five new Rust tests, 78 CLI comparisons, 45 parser observations and seven isolated controls. The original production test and the discarded expression probe reproduced both stored witnesses byte for byte over the same 4,202 inputs. The review checks stored Lean records and the prior five-build evidence. It does not rerun Lean, the entire Rust matrix or the historical Full Gate.

The [negative controls](controls.log) rejected a changed witness, a rewritten manifest, extra and missing packet members, a changed compiler file and a missing regression test. All changes were confined to temporary exports.

The [initial check](run.log) covered CLI replay. An [intermediate run](review.log) failed when the additional Rust witness script required Git HEAD in a plain export. The final version preserves the script and supplies a detached checkout of the pinned commit.

## Decision still required

Review the [two-file source delta](../mir-expression-candidate/inventory.log) and determine whether a separate candidate baseline may be established while retaining historical checks. The [historical Full Gate failure](../mir-expression-candidate/full-gate.log) remains open. This local report grants no independent acceptance, scope change, merge authorization or production approval.
