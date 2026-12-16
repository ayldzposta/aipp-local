# Local export of the first P1 review batch

The export puts the exact migration ZIP, the 33 role assignments, the three reviewer briefs, criterion review notes and verification instructions into one shareable file. The root README records the Git checkout needed for source review and reproduction. The nested migration ZIP retains its original bytes. The bundle contains an outer manifest and uses the existing archive and assignment checker before writing. [Review assignments](../p1-first-review-batch/targets.csv) · [Verification command](../p1-review-batch-check/README.md)

From the P1 checkout, pass the original migration archive and a new output path.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-first-review-export/export.py \
  --archive /path/to/migration/aiplus-evidence-29725119.zip \
  --output /path/to/AIpp-P1-first-review.zip
```

The exporter creates a local file. The reviewer needs the recorded source checkout for source links and independent execution. The package carries exactly the assigned unsigned review inputs. Signature collection remains governed by the existing gate.

Two exports from the same snapshot produced byte-identical results. The checker rejected an output collision and the later Full Gate ZIP. Rechecking an extracted copy validated all outer manifest entries, the unchanged inner ZIP and all 33 assignments on the migration binding. [Verification log](verification.log)
