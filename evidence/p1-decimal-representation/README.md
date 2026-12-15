# P1 NUM-001-04 finite Decimal representation

The accepted Rust implementation defines Decimal with private integer coefficient and exponent fields. Its value-producing paths are the finite text parser, exact Int constructor, sign change and arithmetic. The parser accepts digit mantissas with an optional point and bounded exponent. It goes through the shared rounding function. The checked arithmetic path returns None for exponent overflow and zero division. The interpreter and MIR wrap this same type and use its parser and Int constructor. The inspected type and its constructors expose no NaN or Infinity variant or public floating-point conversion.

The probe links the existing compiled aiplus library. Six rejected strings, three finite parse/display roundtrips, two exact Int constructions and two arithmetic failures exercise the public API. The existing Decimal test target also runs the 120-row reference corpus. This source inspection and bounded execution evidence leaves signed review and formal correspondence open.

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-decimal-representation/replay.py` and `RUSTUP_TOOLCHAIN=1.75.0 cargo test --locked --offline --test decimal`.
