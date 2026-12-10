# P1 signed review intake

This helper runs the existing atomic gate with the exact reviewed migration evidence and checks its binding against the P1 handoff index. It uses a private temporary output path. Existing source, evidence files and acceptance reports are read-only inputs. The helper issues no assignments or signatures.

Run from the P1 repository root. The unsigned preflight reports the verified packet and the current production block.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-approval-intake/check.py --preflight
```

For signed intake, provide the authorized public-key registry, its independently established SHA-256 value and the signed review statements for this packet. The existing gate validates role, binding, expiry and Ed25519 signatures.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-approval-intake/check.py \
  --registry /path/to/reviewers.json \
  --registry-pin INDEPENDENTLY_VERIFIED_SHA256 \
  --approvals /path/to/signed-approvals.json
```

The helper returns the actual gate exit code after confirming the evidence binding. Exit 2 indicates the expected production block. Invalid intake returns 3. The checked cases cover unsigned preflight, missing inputs and a mismatched registry pin. Signed production inputs remain pending. [Verification log](verification.log) · [P1 review queue](../../docs/P1_CRITERION_REVIEW_QUEUE.md) · [Underlying verifier](../../conformance/approval.py)
