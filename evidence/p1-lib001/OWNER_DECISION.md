# LIB-001 minimum R1 API decision

On 10 December 2026 the project owner approved `print(String)` as the minimum R1 contract. The R1 draft expresses the signature as `print(value: String) -> Unit`. This decision resolves the owner-side scope question recorded in the P1 review packet. Scalar input behavior outside the approved minimum remains a separate observed surface for review. [R1 API draft](../../conformance/STANDARD_LIBRARY.md) · [P1 scope discussion](../../requirements/P1_SRS_CLAUSE_REVIEW.md)

The table records candidate fixture outcomes for independent technical, QA and security review. Each row was reproduced on the pinned executable using both `run` and `run-mir`.

| Case | Input | Observed result |
|---|---|---|
| Positive | `print("hello")` | Exit 0, stdout `hello\n`, empty stderr |
| Boundary | `print("")` | Exit 0, stdout `\n`, empty stderr |
| Negative type control | `print([1])` | Exit 1, empty stdout, `SEM003` at bytes 10..20 with message `unsupported builtin value type` |
| Negative arity control | `print()` | Exit 1, empty stdout, `SEM007` at bytes 10..17 with message `builtin argument count mismatch` |

The owner decision covers the minimum signature. QG-10 and the LIB-001 gate state still require review of candidate oracles, the applicable I/O failure obligation, evidence linkage and independent approval. The bound .119 atomic LIB-001 record remains PARTIAL. [Coverage policy](../../conformance/COVERAGE_POLICY.json) · [Prior bound traceability](../../requirements/NORMATIVE_TRACEABILITY.csv) · [Exact observations](observations.json)
