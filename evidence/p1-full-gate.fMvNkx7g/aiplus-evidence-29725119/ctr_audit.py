"""Strict CTR log audit; not independent kernel execution."""
import hashlib,json,re,sys
from pathlib import Path
import ifa_audit
ROOT=Path(__file__).resolve().parent
EXPECTED={ 'AIpp.CTR.'+n: ['propext'] if n=='forwardRun' else [] for n in ('projection','forwardRun','observe','stutter','initialWitness') }
def require(ok,msg):
    if not ok: raise ValueError(msg)
def sources():
    m=json.loads((ROOT/'ctr-manifest.json').read_text()); base=ifa_audit.manifest(); ifa_audit.sources(base)
    require(m['lean_version']==base['version']=='4.19.0' and m['lean_commit']==base['commit']=='6caaee842e94','toolchain')
    require(m['theorems']==list(EXPECTED) and m['exact_axioms']==EXPECTED,'manifest inventory')
    require(set(m['dependencies'])=={'FSS.lean','CRP.lean','lean-toolchain','ifa-manifest.json'},'dependency inventory')
    for n,h in dict(m['dependencies'], **{'CTR.lean':m['sha256']}).items():
        require(hashlib.sha256((ROOT/n).read_bytes()).hexdigest()==h,'source mismatch '+n)
    require(not re.search(r'\b(sorry|admit|axiom|unsafe)\b',(ROOT/'CTR.lean').read_text()),'forbidden proof construct')
    return m
def audit(log):
    lines=log.splitlines(); require(bool(lines) and bool(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',lines[0])),'Lean version mismatch')
    seen={}
    for line in lines[1:]:
        m=re.fullmatch(r"'([^']+)' (?:does not depend on any axioms|depends on axioms: \[([^\]]+)\])",line)
        require(m is not None,'unexpected output'); n,a=m.groups(); require(n not in seen,'duplicate theorem'); seen[n]=[] if a is None else sorted(a.split(', '))
    require(seen==EXPECTED,'exact axiom mismatch')
if __name__=='__main__':
    sources()
    if sys.argv[1:] == ['emit']:
        for n in ('FSS.lean','CRP.lean','CTR.lean'): print((ROOT/n).read_text())
        for n in EXPECTED: print('#print axioms '+n)
    elif len(sys.argv)==3 and sys.argv[1]=='audit':
        audit(Path(sys.argv[2]).read_text()); print('CTR audit: 5 exact theorem names, pinned source and Lean, exact axiom sets PASS')
    else: raise SystemExit('unknown command')
