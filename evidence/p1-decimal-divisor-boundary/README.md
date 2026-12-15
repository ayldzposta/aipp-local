# P1 FR-032-B divisor boundary

The [RC-01 crosswalk](../p1-rc01-crosswalk/README.md) identifies missing positive and boundary groups in the bound FR-032-B criterion. This candidate keeps the numerator fixed at the least positive subnormal. Dividing by that same nonzero value returns 1. Replacing the divisor with zero returns RUN002 with empty stdout. Both observations were checked in the interpreter and MIR. Keeping the numerator fixed isolates divisor validity and avoids overflow from a large quotient.

The existing bound negative fixture remains in place. The reviewer must confirm how this pair is classified and bound and must sign the applicable decision. Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-decimal-divisor-boundary/replay.py target/debug/aiplus`.
