# QG-10 standard-library calls through project entry points

The R1 API draft lists `length` under `std.collections`, `byte_length` under `std.string`, and `abs` under `std.math`. The replay checks nine source cases with the project semantic checker and both project execution modes. It supplements the existing single-file observations. [Library draft](../../conformance/STANDARD_LIBRARY.md) · [Earlier call-form replay](../p1-api-call-forms/README.md)

| Calls | Observed result |
|---|---|
| Bare `abs(0-3)` with and without `import std.math` | Both project execution paths exit 0 and print `3\n`. |
| Bare `length(xs)` and `byte_length("é")` after the standard imports | Both project execution paths print `0\n2\n` for an empty typed list and one two-byte character. |
| `math.abs`, `std.math.abs`, `collections.length` and `string.byte_length` | All three project modes reject the exact tested forms with SEM009. The fully qualified math case receives the call-target message. The shorter forms receive the method-call message. |
| Bare `abs(-3)` after import | Project semantic checking succeeds and the interpreter prints `3\n`. Project MIR reports MIR001 during lowering. |
| `helper.answer()` from an ordinary imported module | Both project execution modes print `3\n`. This exercises the ordinary qualified-call path. |

The project linker rewrites calls through ordinary import aliases. It preserves standard imports and resolves bare built-in identifiers through the intrinsic registry. QG-10 review needs to specify whether the library module labels imply callable qualification and whether prefix-minus inputs must run through the R1 MIR profile. These are separate oracle decisions for the pending contracts. [Project linker](../../src/linking.rs#L9) · [Intrinsic registry](../../src/stdlib.rs#L4) · [Prefix lowering observation](../p1-unary-lowering/README.md)

Run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus`, then `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-qg10-project-library/replay.py target/debug/aiplus`. The log records 27 CLI outcomes, 18 existing Rust tests and successful verification of the recorded Full Gate covering `ea50ca4`. [Verification log](verification.log)
