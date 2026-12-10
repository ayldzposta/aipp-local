# P1 RC-01 Decimal rounding matrix

The Decimal primitive is allocated to R1 by the recorded RC-01 owner decision. Technical disposition and exact gate fixture links remain pending. This bounded matrix compares the CLI with Python's decimal arithmetic configured for 34 digits, adjusted exponents -6143 through 6144, ties-to-even rounding, and clamping.

| Review target | Candidate evidence |
| --- | --- |
| FR-032-A | The exact sum compares numerically equal to 3.50 in both modes. The program writes the bytes for `3.5\n`. |
| NUM-001-01 | Subtraction, multiplication and division ties at the 34-digit boundary agree with the reference. |
| NUM-001-02 | The normal-to-subnormal subtraction and the upper finite case agree with the reference. |
| FR-032-B and NUM-001-03 | Subnormal ties and near-ties agree. At the upper end, the below-half addition remains finite and the half-step addition returns RUN002. Division by zero also returns RUN002. |

The replay covers fourteen source programs and two execution modes. It compares numeric value independently of formatting and checks RUN002 for trapped reference overflow and zero division. It leaves exhaustive arithmetic correspondence, NUM-001-04 and signed gate acceptance open.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-decimal-rounding-matrix/replay.py target/debug/aiplus`.
