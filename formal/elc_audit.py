"""Pinned candidate axiom inventory; fail closed on any unexpected output."""
import hashlib,json,re,sys
from pathlib import Path
import ifa_audit
ROOT=Path(__file__).resolve().parent
EXPECTED={'AIpp.ELC.'+n:[] for n in ('dispatchTop','allocationCoupling','rejectConservation','authenticatedReach','dispatchPayload','dispatchAccount','witness')}
def expected_line(n, axioms):
    return "'"+n+"' "+('depends on axioms: ['+', '.join(axioms)+']' if axioms else 'does not depend on any axioms')
def require(ok,msg):
    if not ok: raise ValueError(msg)
def sources():
    m=json.loads((ROOT/'elc-manifest.json').read_text()); ifa_audit.sources(ifa_audit.manifest())
    require(m['theorems']==EXPECTED,'theorems');require(set(m['files'])=={'FSS.lean','RSP.lean','IRA.lean','HAC.lean','ELC.lean','lean-toolchain','ifa-manifest.json','hac-manifest.json','ira-manifest.json'},'files')
    for n,h in m['files'].items(): require(hashlib.sha256((ROOT/n).read_bytes()).hexdigest()==h,'hash '+n)
    require(not re.search(r'\b(sorry|admit|axiom|unsafe)\b',(ROOT/'ELC.lean').read_text()),'proof construct')
def audit(log):
    lines=log.splitlines();require(bool(lines) and bool(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',lines[0])),'toolchain')
    require(len(lines)==8 and set(lines[1:])=={expected_line(n,a) for n,a in EXPECTED.items()},'exact axioms')
if __name__=='__main__':
    sources()
    if sys.argv[1:]==['emit']:
        for n in ('FSS.lean','RSP.lean','IRA.lean','HAC.lean','ELC.lean'): print((ROOT/n).read_text())
        for n in EXPECTED: print('#print axioms '+n)
    elif len(sys.argv)==3 and sys.argv[1]=='audit': audit(Path(sys.argv[2]).read_text());print('ELC strict audit: 7 exact theorem names and axiom sets PASS')
    else: raise SystemExit('unknown command')
