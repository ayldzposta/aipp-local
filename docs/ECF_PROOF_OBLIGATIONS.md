# ECF proof obligations

All obligations below remain unproven universally.

| Obligation | Required certificate or argument |
|---|---|
| Transition completeness | Every supported concrete step has a corresponding abstract edge or terminal; include panic, resource failure and cleanup end. |
| Registration conservation | Unique dynamic IDs partition into registered, executing, completed, interrupted, aborted; prove initialization and preservation for each transition. |
| Exactly-once | At most one dispatch and terminal disposition per ID; eventual disposition only under stated termination/progress assumptions. Aborted pending cleanup need not execute. |
| LIFO | Dispatch removes top active registration; prove nested continuation and unwind ordering. |
| Continuation | Typed reason, payload identity, destination and cancellation preserved by simulation. |
| Root soundness | RequiredRoots(s) subset of GCRoots(s); transitive closure survives collection, including temporary and suspended roots. |
| Fallback | All required managed slots included when root map unavailable; cover file and budget triggers. |
| Convergence | Finite domain or justified widening; monotone transfer and bounded checker; exhaustion fails closed. Not program termination. |
| Independence | Checker validates separately specified transition rules, not just shared saturation. |
| Resource contract | Portable logical charge or explicit host ABI/capacity scope. |

ECP checks local normal push/dispatch and liveness inequalities, not universal concrete refinement.
