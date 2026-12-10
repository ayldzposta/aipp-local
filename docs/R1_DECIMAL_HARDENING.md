# v0.1.13 — Decimal128 & Runtime Hardening

Baseline: v0.1.12, all 57 source hashes match supplied report(4).json. NUM-001 in REQ v1.0.0-rc.1 §35.2 governs finite decimal arithmetic.

Implemented (not yet compiled): exact decimal digit intermediates, 34-digit half-even rounding, adjusted exponent upper bound 6144, minimum quantum 1e-6176, rounded underflow, checked overflow and division by zero. Scientific decimal literals are an experimental syntax extension pending grammar approval. Canonical numeric equality ignores trailing zeros and signed zero. No IEEE encoding, status flags, NaN or Infinity. Decimal remainder is a language extension. Large exponent gaps allocate bounded digit vectors; performance is not measured. Decimal MIR supports literals, binary arithmetic, comparison and scalar calls; unary decimal MIR and invalid-literal diagnostic equivalence remain open.

Explicit iterative MIR frame stack replaces host recursion, retaining 64-frame and 100000-step limits. GC allocation protects prospective child edges during collection. Return/defer allocation stress test added. Imported modules can define local nominal types, return them through exported functions and use inferred types in callers. Qualified type syntax, direct cross-module constructors, full aggregate MIR, generalized specialization rewriting and external resource lifecycle remain open. No requirements are waived.

Reference corpus: 120 deterministic cases generated using Python decimal Context(prec=34,Emin=-6143,Emax=6144,ROUND_HALF_EVEN,clamp=1), seed 1313. Rust test consumes the TSV. Reference generation is not a Rust test execution. Boundary tests separately cover ties, subnormals and overflow. Existing nonterminating rejection test changed to rounded result as required by NUM-001. Four new AST/MIR pairs. 124 Rust test declarations, 21 differential pairs, 50 top-level checks expected.

Verification: baseline hashes, Python syntax, shell syntax, RTM structure checked. Rust/Cargo absent; all compiler and runtime results remain NOT-RUN. R1 approval blocked. Independent review and full atomic conformance remain required.
