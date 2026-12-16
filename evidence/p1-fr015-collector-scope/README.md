# FR-015-A reachability and reclaim across collector builds

The bound FR-015-A criterion has four passing references and is evidence-ready at criterion level. Its `heap_cycle_roots` test includes a rooted two-object cycle and an unrelated self-cycle. This P1 replay uses two separate two-object cycles and a bridge from the explicit root to the kept cycle. It builds and calls the actual `aiplus::heap::Heap` selected by each of the five Full Gate feature configurations. [Existing cycle test](../../tests/rsc294.rs) · [Collector selection](../../src/lib.rs#L51)

| Collection | Expected and observed on all five builds |
|---|---|
| Root points through a bridge to one cycle | Both handles of the rooted cycle and the bridge survive. The two handles of the unrelated cycle are reclaimed. |
| Remove the bridge edge, keep the root | The formerly reachable cycle is reclaimed, and only the root survives. |
| Remove the final root | The last object is reclaimed. The live object and byte counts return to zero. |

The replay checks handle identity as well as the count of removed objects. The inputs isolate transitive marking and reclamation with explicit roots. PO-03 still needs proof that all runtime roots are supplied. PO-04 needs a general argument for the approved backends. The feature runs supply scoped observations under the current GC freeze. [Production proof obligations](../../requirements/PRODUCTION_PO_CLOSURE.md) · [QG-15 blocker](../../requirements/PRODUCTION_BLOCKERS.md)

QG-15 still needs a review of the FR-001-A and FR-015-A oracles, approval of the applicable runtime scope, and a complete bound blocker policy. The FR-001-A trial proposes the syntax boundary, and this probe supplies a distinct reachability boundary for FR-015-A. Both are candidates. [FR-001-A trial](../p1-fr001-cli-coverage/README.md)

Use `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr015-collector-scope/replay.py` from the P1 checkout. The log records 15 collection observations, 15 existing RSC tests and verification of the preserved Full Gate for source snapshot `ea50ca4`. [Verification log](verification.log)
