"""Fresh Lean extraction and deterministic graph validation, not external attestation."""
import hashlib,json,re,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
STAGES='ifa cfa ctr ira hac elc flp cpr uro ilc afr tcr plr prb mio ecfr rtr'.split()
KINDS={'axiom','theorem','definition','opaque','inductive','constructor','recursor','quotient'}
def require(ok,msg):
    if not ok: raise ValueError(msg)
def sha(b): return hashlib.sha256(b).hexdigest()
def inventory():
    out={}
    for s in STAGES:
        m=json.loads((ROOT/(s+'-manifest.json')).read_text())
        out[s]=m.get('exact_axioms',m['theorems'])
    names=[n for m in out.values() for n in m]
    require(len(names)==len(set(names))==187,'root inventory')
    require(sum(not a for m in out.values() for a in m.values())==148,'axiom inventory')
    return out
def parse(text):
    nodes={}
    for line in text.splitlines():
        fields=line.split('\t'); require(len(fields)>=4 and fields[0]=='KDG','unexpected Lean output: '+line)
        _,n,k,*deps=fields
        if deps==['']: deps=[]
        require(n and n not in nodes and k in KINDS and all(deps) and len(deps)==len(set(deps)),'invalid node '+n)
        nodes[n]={'kind':k,'deps':sorted(deps)}
    return nodes
def closure(nodes,root):
    seen=set(); todo=[root]
    while todo:
        n=todo.pop()
        if n in seen: continue
        require(n in nodes,'missing node '+n); seen.add(n); todo.extend(nodes[n]['deps'])
    return seen
def validate(nodes,expected):
    reachable=set(); roots={}
    for n,ax in sorted(expected.items()):
        require(n in nodes and nodes[n]['kind']=='theorem','missing theorem '+n)
        c=closure(nodes,n); reachable.update(c)
        actual=sorted(x for x in c if nodes[x]['kind']=='axiom')
        require(actual==sorted(ax),'axiom mismatch '+n+': '+str(actual))
        roots[n]={'axioms':actual,'direct_theorems':sorted(x for x in nodes[n]['deps'] if nodes[x]['kind']=='theorem'),'transitive_theorems':sorted(x for x in c-{n} if nodes[x]['kind']=='theorem')}
    require(reachable==set(nodes),'unreachable node')
    return {'nodes':nodes,'roots':roots}
def extract():
    version=subprocess.check_output(['lean','--version'],cwd=ROOT,text=True).strip()
    require(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',version),'Lean pin')
    result={}
    for s,expected in inventory().items():
        emitted=subprocess.check_output([sys.executable,s+'_audit.py','emit'],cwd=ROOT,text=True)
        source='\n'.join(l for l in emitted.splitlines() if not l.startswith('#print axioms '))
        names=', '.join(json.dumps(n)+'.toName' for n in sorted(expected))
        # Import Lean before historical declarations; separate environment per audit layer.
        code='import Lean\n'+source+'\n'+(ROOT/'KDG.lean').read_text()+'\nrun_cmd do\n  let env ← Lean.getEnv\n  liftM <| AIpp.KDG.walk env ['+names+'] {}\n'
        p=subprocess.run(['lean','--stdin'],cwd=ROOT,input=code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
        require(p.returncode==0,'Lean extraction '+s+'\n'+p.stdout)
        result[s]=validate(parse(p.stdout),expected)
    return {'schema':1,'lean':version,'sources':{p.name:sha(p.read_bytes()) for p in sorted(ROOT.iterdir()) if p.suffix=='.lean' or p.name.endswith('-manifest.json') or p.name=='lean-toolchain'},'stages':result}
def canonical(g): return (json.dumps(g,sort_keys=True,indent=2)+'\n').encode()
def compare(observed,fresh): require(observed==fresh,'graph differs from fresh extraction')
if __name__=='__main__':
    require(len(sys.argv)==2,'usage: kdg_audit.py OUTPUT.json')
    first=canonical(extract()); second=canonical(extract()); compare(first,second)
    p=Path(sys.argv[1]); p.write_bytes(first)
    p.with_suffix('.sha256').write_text(sha(first)+'\n')
    print('KDG strict audit: 187 roots; fresh replay exact match; SHA256='+sha(first))
