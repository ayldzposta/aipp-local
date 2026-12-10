"""Extend KDG2 with five isolated environments; recorded evidence is not independent attestation."""
import json,re,subprocess,sys,zipfile
from pathlib import Path
import kdg_audit as k
import kdg2_audit as d
ROOT=k.ROOT
PIN='a9a2229442acd811edcddb901b47a1b069cd779340dfd9695c968da434227875'
EXTRA={'ewr':('ewr/EWR.lean','EWR',6),'mit':('mit/MIT.lean','MIT',4),'mlr':('mlr/MLR.lean','MLR',3),'lcp98':('lcp98/LCP.lean','LCP98',2),'lip99':('lip99/LIP.lean','LIP99',10)}
def baseline():
 p=ROOT.parent/'audit-history/aiplus-evidence-29725100.zip'
 k.require(k.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist(); prefix='aiplus-evidence-29725100/'
  k.require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 k.require(len(pairs)==len(sums)==222 and sums=={n:k.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']); k.require(len(r['source_sha256'])==708 and r['gate']=='APPROVAL BLOCKED','baseline gate')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: k.require(k.sha((ROOT.parent/n).read_bytes())==h,'source drift '+n)
 return f

def inventory(f):
 r=json.loads(f['ecr11-review.json']); rows=r['theorems']; out=d.inventory()
 def ax(s):
  if s=='does not depend on any axioms': return []
  k.require(re.fullmatch(r'depends on axioms: \[[^\]]+\]',s),'axiom format')
  return sorted(s.split('[',1)[1][:-1].split(', '))
 for s,(path,ns,count) in EXTRA.items():
  names=re.findall(r'^#print axioms (AIpp\.'+ns+r'\.\w+)$',(ROOT/path).read_text(),re.M)
  k.require(len(names)==len(set(names))==count,'roots '+s)
  out[s]={n:ax(rows[n]) for n in names}
 flat=[(n,sorted(a)) for stage in out.values() for n,a in stage.items()]
 k.require(len(flat)==len(dict(flat))==227 and sum(not a for n,a in flat)==185,'inventory counts')
 k.require(dict(flat)=={n:ax(a) for n,a in rows.items()},'inventory reconciliation')
 k.require(set(r['kdg_missing'])=={n for s in EXTRA for n in out[s]},'missing roots reconciliation')
 return out

def source(s):
 code=(ROOT/EXTRA[s][0]).read_text()
 if s in {'lcp98','lip99'}: code=(ROOT/'mlr/MLR.lean').read_text()+'\n'+code
 return '\n'.join(l for l in code.splitlines() if not l.startswith('#print axioms '))

def extract(f):
 inv=inventory(f); historical=d.extract(d.baseline())
 k.require(k.canonical(historical)==f['kdg2-graph.json'],'historical graph drift')
 stages=dict(historical['stages'])
 for s in EXTRA:
  names=', '.join(json.dumps(n)+'.toName' for n in sorted(inv[s]))
  code='import Lean\n'+source(s)+'\n'+(ROOT/'KDG.lean').read_text()+'\nrun_cmd do\n  let env ← Lean.getEnv\n  liftM <| AIpp.KDG.walk env ['+names+'] {}\n'
  p=subprocess.run(['lean','--stdin'],cwd=ROOT,input=code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
  k.require(p.returncode==0,'Lean extraction '+s+'\n'+p.stdout)
  stages[s]=k.validate(k.parse(p.stdout),inv[s])
 return dict(schema=3,lean=historical['lean'],historical_sha256=k.sha(f['kdg2-graph.json']),historical_sources=historical['sources'],sources={n:k.sha((ROOT/n).read_bytes()) for n in ['KDG.lean','kdg3_audit.py']+[v[0] for v in EXTRA.values()]},stages=stages,production_approval='BLOCKED',independent_extraction=False)

def main(out):
 f=baseline(); first=k.canonical(extract(f)); second=k.canonical(extract(f)); k.compare(first,second)
 p=Path(out); p.write_bytes(first); p.with_suffix('.sha256').write_text(k.sha(first)+'\n')
 print('KDG3 strict audit: 227 roots; historical graph exact; fresh replay exact; SHA256='+k.sha(first))
if __name__=='__main__':
 k.require(len(sys.argv)==2,'usage: kdg3_audit.py OUTPUT.json'); main(sys.argv[1])
