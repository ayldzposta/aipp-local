# Decimal subnormal division and single rounding

NUM-001 requires one rounding from the exact arithmetic intermediate. The probe compares two CLI paths with a decimal128 Python context and distinguishes the required rounding from a two-stage reference that first rounds to 34 significant digits with a wider exponent range. Six signed source cases ran in both `run` and `run-mir`. [NUM-001](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L1927) · [RC-01 crosswalk](../p1-rc01-crosswalk/README.md)

| Exact quotient magnitude | Both CLI modes and single rounding | Two-stage reference |
|---|---|---|
| Just above `1.5e-6176` | `2e-6176` | `2e-6176` |
| Exactly `1.5e-6176` | `2e-6176` | `2e-6176` |
| Just below `1.5e-6176` | `1e-6176` | `2e-6176` |

Negative inputs produced the corresponding negative values. All twelve runs exited 0 with empty stderr. Fourteen existing Decimal tests passed. The initial reference assertion failed before any CLI case ran because the first set of divisors did not distinguish the rounding paths. The revised fixtures use the midpoint between the first two positive subnormals. [Successful verification](verification.log) · [Initial reference failure](initial-reference.log)

The just-below case is candidate boundary evidence for NUM-001-01 and FR-032-B. Technical review and an approved gate fixture binding remain open.

```sh
export RUSTUP_TOOLCHAIN=1.75.0
cargo build --locked --offline --bin aiplus
python3 -u evidence/p1-decimal-single-rounding/replay.py target/debug/aiplus
cargo test --locked --offline --test decimal
```
