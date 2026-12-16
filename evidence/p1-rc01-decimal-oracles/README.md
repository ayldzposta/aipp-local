# RC-01 Decimal range and FR-032 oracle review

The owner allocated primitive Decimal to R1 and the extended library to R8. RC-01 remains open. This replay uses one locked, offline release build for both CLI modes. It checks exact exit codes, stdout and diagnostics with the temporary source path normalized. [Scope allocation](../../conformance/SCOPE_DECISIONS.json) · [Criterion crosswalk](../p1-rc01-crosswalk/README.md)

## NUM-001-02 literal range

Both modes accepted the greatest finite literal, the least normal and subnormal literals, and a smaller literal that rounds to zero. Both modes rejected `1e6145d` when used directly. The interpreter reported `RUN002` at the literal span and MIR reported `MIR001` at `0..0`.

| Source body | Interpreter | MIR |
|---|---|---|
| `print(1e6145d)` | Exit 1, empty stdout, `RUN002` | Exit 1, empty stdout, `MIR001` |
| `print(7);print(1e6145d)` | Exit 1, `7\n`, `RUN002` | Exit 1, empty stdout, `MIR001` |
| `if false{print(1e6145d)};print(7)` | Exit 0, `7\n`, empty stderr | Exit 1, empty stdout, `MIR001` |

Both paths use the shared Decimal parser. The interpreter calls it when evaluating the expression and attaches a range diagnostic. MIR calls it while lowering the expression and maps rejection to its unsupported-construct diagnostic. Selecting a common rejection stage affects partial output and untaken branches. The NUM-001-02 negative oracle therefore needs an explicit profile decision on whether an invalid literal fails before execution or only when evaluated, and the expected diagnostic. That decision controls any subsequent compiler correction. [Interpreter evaluation](../../src/runtime.rs#L46) · [MIR lowering](../../src/mir.rs#L35)

## FR-032 fixture groups

| Criterion | Positive | Negative | Boundary |
|---|---|---|---|
| FR-032-A | Existing addition fixture yields `3.5\n`, the numeric value 3.50 | Decimal plus Float is rejected with `SEM003` | Addition just below the upper overflow rounding point yields the greatest finite Decimal |
| FR-032-B | `3d/2d` yields `1.5\n` | Existing zero-divisor fixture yields `RUN002` | A fixed least-positive-subnormal numerator yields `RUN002` at divisor zero and `1\n` at the least positive divisor |

The trial assigns the existing addition fixture to FR-032-A's positive group. The current group also links `decimal_round`, which performs division. Both trial groups of mappings satisfy the existing coverage predicate. Removing any individual observation makes its criterion incomplete. The unsigned candidate criterion results are PARTIAL. Review must confirm that mixed-type refusal belongs to FR-032-A and that the paired divisor comparison is the intended FR-032-B boundary. The trial leaves the four NUM-001 dependencies, RC-01 evidence completeness and all signature requirements open. [Protected gate](../../conformance/atomic_gate.py#L22)

From the P1 checkout, run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --release --locked --offline --bin aiplus` and `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-rc01-decimal-oracles/replay.py target/release/aiplus`. The log contains the 28 CLI outcomes, all 14 missing-observation controls, and the Decimal test and recorded Full Gate verification results. [Commands and results](verification.log)
