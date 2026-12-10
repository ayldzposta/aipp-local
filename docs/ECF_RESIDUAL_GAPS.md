## Residual gaps and acceptance conditions

| ID | Status | Evidence/source | Remaining | Acceptance condition |
|---|---|---|---|---|
| GAP-01 Scalar payload authentication | PARTIAL | PVA/RTA/ACA; semantic_correspondence.rs check_payloads | Legacy failure scope and same-type coordinated mutations remain | Authenticate scalar payloads on every supported audit path; targeted Int/Bool mutations. |
| GAP-02 Return destination overwrite | PARTIAL | HDA; semantic_correspondence.rs:26,51,176,384 | Exact BEFORE only on opt-in success path | Remove legacy exception in strict supported scope; test aliased and failed transfers. |
| GAP-03 Interrupted return continuation | PARTIAL | NCI; mir.rs nci_interrupted_return | Scalar interruption tested; managed and result propagation missing | Test managed return and result propagation interrupted by panic and resource failure. |
| GAP-04 Panic during nested cleanup | PARTIAL | NCI; mir.rs nci_nested_double_panic | Finite double-panic test, no general transition proof | Prove interruption/abort conservation and terminal uniqueness for arbitrary nesting. |
| GAP-05 Nested cleanup LIFO | PARTIAL | NCI; ECP esl.rs:170-175 | Local normal dispatch only; no universal dynamic proof | Prove stack order on all normal and exceptional transitions. |
| GAP-06 Independent collection history | PARTIAL | ICH/HDA/ACA; semantic_correspondence.rs:347-390 | Restricted opt-in history, legacy trace-dependent replay | Bind all supported collection events and failure histories independently. |
| GAP-07 Historical periodic rollback | PARTIAL | ICH/HSR; semantic_correspondence.rs | Finite pressure and periodic cases; no complete matrix | Test earlier periodic pruning, same-step periodic/pressure and rollback aliases. |
| GAP-08 Runtime root-map fallback | OPEN | mir.rs:135-148 | File instructions and bounded analysis fallback not independently modeled | Force both fallback triggers and prove conservative root inclusion. |
| GAP-09 Coordinated adversarial coverage | PARTIAL | ACA; mir.rs aca_ tests | Rejection not isolated; same-type forgery absent | Isolate checks with authentic controls; mutate same-type identities and coordinated records. |
| GAP-10 Successful recursive return | PARTIAL | ACA; mir.rs aca_recursive_identity_and_payload | Finite depth and shared object only | Cover recursive aliases, destination overwrite and cleanup interruption. |
| GAP-11 Universal root soundness and exceptional CFG completeness | OPEN | esl.rs:148-200; cleanup_audit.rs | Shared saturation, normal local checks, no concrete refinement | Independent transition kernel; inductive simulation, root inclusion and exactly-once proof. |
| GAP-12 Allocator-independent contract | OPEN | semantic_correspondence.rs predictor; resource_accounting.rs | Host ABI/capacity and shared ledger assumptions | Specify portable logical charge or explicitly constrain ABI and allocator scope. |

