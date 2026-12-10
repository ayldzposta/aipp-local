# v0.1.12 — Generic Aggregates & Runtime Completion

Baseline: v0.1.11, historical report archived. No REQ changes.

| Debt | Implementation | Remaining |
|---|---|---|
| B04/B05 | Nominal parameterized aggregate types, constructor inference/context, member substitution, enum payload validation | No pattern matching or aggregate MIR |
| B03/B07 | Concrete aggregate type layout API, generic function unification/substitution through aggregates | No physical layout, complete specialization or native code |
| B08 | Temporary handle roots around expression/statement evaluation, pending propagation roots, collection at allocation limit | No byte quota, stress/fuzz validation pending |
| B09 | Double-panic abort flag across frames | External resource handles/close and fuel-exhaustion cleanup not implemented |
| B11 | Exact bounded decimal coefficient/scale runtime, arithmetic, comparison, formatting, mixed integer multiplication | Not IEEE decimal128: no rounding, full exponent range, subnormal support; nonterminating division rejected |
| B10 | Reject imported function references to entry aggregate types/constructors/members | Function-only linker; no exported aggregate types, lexical alias resolution incomplete |
| B12/B13/B14 | 19 new regression tests; blocked binary-version evidence recorded | Full equivalence, atomic evidence, independent approval open |

Decimal subset: signed i128 coefficient, normalized scale 0..34, coefficient <= 34 digits. Intermediate i128 overflow fails closed, even if a mathematical result could fit. No float fallback. This is experimental, not NUM-001 compliance. Concrete aggregate layout API reports observed types and substituted member types, not recursive layout closure or ABI offsets. Runtime values remain erased after static checks. Generic aggregate constructors use existing grammar and infer from fields/payload or expected type.

Rust/Cargo unavailable in authoring environment. All new Rust tests NOT-RUN; do not infer pass from prior evidence. Structural validator only. R1 APPROVAL BLOCKED.
