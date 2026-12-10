"""Pinned candidate axiom inventory; fail closed on any unexpected output."""
import hashlib,json,re,sys
from pathlib import Path
import cpr_audit
ROOT=Path(__file__).resolve().parent
EXPECTED={'AIpp.URO.'+n:[] for n in ('rootCompleteness','rootSoundness','reachMono','reachExact','closedSound','cycleWitness')}
def expected_line(n, axioms):
    return "'"+n+"' "+('depends on axioms: ['+', '.join(axioms)+']' if axioms else 'does not depend on any axioms')
def require(ok,msg):
    if not ok: raise ValueError(msg)
def sources():
    m=json.loads((ROOT/'uro-manifest.json').read_text()); cpr_audit.sources()
    require(m['theorems']==EXPECTED,'theorems');require(set(m['files'])=={'URO.lean','CPR.lean','lean-toolchain','cpr-manifest.json'},'files')
    for n,h in m['files'].items(): require(hashlib.sha256((ROOT/n).read_bytes()).hexdigest()==h,'hash '+n)
    require(not re.search(r'\b(sorry|admit|axiom|unsafe)\b',(ROOT/'URO.lean').read_text()),'proof construct')
def audit(log):
    lines=log.splitlines();require(bool(lines) and bool(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',lines[0])),'toolchain')
    require(len(lines)==7 and set(lines[1:])=={expected_line(n,a) for n,a in EXPECTED.items()},'exact axioms')
if __name__=='__main__':
    sources()
    if sys.argv[1:]==['emit']:
        for n in ('URO.lean',): print((ROOT/n).read_text())
        for n in EXPECTED: print('#print axioms '+n)
    elif len(sys.argv)==3 and sys.argv[1]=='audit': audit(Path(sys.argv[2]).read_text());print('URO strict audit: 6 exact theorem names and axiom sets PASS')
    else: raise SystemExit('unknown command')
