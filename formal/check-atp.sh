#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
lean --version
log=$(mktemp); trap 'rm -f "$log"' EXIT
{ cat FSS.lean CRP.lean LCP.lean RSP.lean RAP.lean ATP.lean
  for t in fallbackIncludes noRedispatch; do printf '\n#print axioms AIpp.FSS.%s\n' "$t"; done
  for t in initial writeRefines nonempty forward simulation observation; do printf '\n#print axioms AIpp.CRP.%s\n' "$t"; done
  for t in rankIncreases terminalNoStep historyBound registrationBound noReturnToRegistered terminalHistory fresh registerCount updateCount conservation dispatchTop; do printf '\n#print axioms AIpp.LCP.%s\n' "$t"; done
  for t in reachMono fallbackReach temporaryRoot liveRoot payloadRoot pendingRoot sweepKeeps sweepDrops collectionSafe reachAfter sweepIdempotent; do printf '\n#print axioms AIpp.RSP.%s\n' "$t"; done
  for t in positiveCost commitBalanced reclaimBalanced stepBalanced runBalanced stepBudget runBudget exactBudget insufficientBudget pressureReject pressureCommit attemptBalanced; do printf '\n#print axioms AIpp.RAP.%s\n' "$t"; done
  for t in sourceExact targetExact slotExact payloadExact beforeExact aliasReject writeExact otherSlot interruptedReject duplicateReject usedMono noReplay; do printf '\n#print axioms AIpp.ATP.%s\n' "$t"; done
} | lean --stdin | tee "$log"
python3 - "$log" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
rows=re.findall(r"'AIpp\.[^']+' (?:does not depend on any axioms|depends on axioms: \[([^\]]*)\])",s)
if len(rows)!=54 or any(set(x.strip() for x in r.split(',') if x.strip())-{'propext','Quot.sound','Classical.choice'} for r in rows):
    raise SystemExit('axiom audit failed')
print('ATP axiom audit: 54 theorem reports, standard axioms only')
PY
