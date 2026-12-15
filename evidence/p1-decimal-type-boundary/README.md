# P1 NUM-001-04 Decimal type boundary

Ten candidate source cases were replayed through the interpreter and MIR. Both paths preserved the exact signed 64-bit Int endpoints in Decimal multiplication. The reverse-order maximum Int case and a fractional product also matched. Mixed Decimal/Float addition in both operand orders and Decimal/Float multiplication failed with SEM003. Decimal plus Int also failed with SEM003, delimiting the observed Int multiplication exception.

The unbound names NaN and Infinity were rejected with SEM001 in Decimal bindings. These source probes establish that the tested spellings are unresolved names. They do not establish a representation invariant across all constructors or deserialization paths.

The existing criterion has bound Decimal/Float rejection observations and incomplete positive and boundary groups. The mixed products supply candidate positive and endpoint observations. Technical review must approve fixture polarity, boundary applicability, and the representation claim before changing the gate mapping. RC-01 and NUM-001-04 remain pending.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` followed by `python3 evidence/p1-decimal-type-boundary/replay.py target/debug/aiplus`.
