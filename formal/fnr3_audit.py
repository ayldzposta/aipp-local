"""Manual classifications and selected checked examples, not universal non-vacuity."""
import json, subprocess, sys, zipfile
from pathlib import Path
import kdg3_audit as d
import kdg_audit as k
import fnr2_audit as f2
ROOT=k.ROOT
PIN='b8a092cbeb5fc100ff47dfda0d37d63d461abb4ec5f59e936c1dd16c0b8591d4'
LABELS={
'EWR': dict(initialInvariant='INITIAL_STATE',stepPreserve='CONDITIONAL_INVARIANT',runPreserve='CONDITIONAL_RUN',terminalAccounting='CONDITIONAL_TERMINAL',dispatchLifo='CONSTRUCTOR_INVERSION',registrationFresh='CONSTRUCTOR_PREMISE'),
'MIT': dict(initialInvariant='EMPTY_INITIAL',stepPreserve='CONSTRUCTOR_BOUND',runPreserve='CONDITIONAL_RUN',allocationFresh='CONDITIONAL_ORDINAL_BOUND'),
'MLR': dict(retirementLength='CONDITIONAL_RETIRE',stepMonotone='CONDITIONAL_STEP',runMonotone='CONDITIONAL_RUN'),
'LCP98': dict(prepend='RUN_CONSTRUCTOR',two='RUN_CONSTRUCTOR'),
'LIP99': dict(disjoint='INCOMPATIBLE_PREMISES',deadAppend='CONDITIONAL_MEMBERSHIP',retirePermanent='CONDITIONAL_RETIRE',stepPermanent='CONDITIONAL_STEP',runPermanent='CONDITIONAL_RUN',noResurrection='INCOMPATIBLE_PREMISES',conservation='STRUCTURAL_ACCOUNTING',freshLive='CONSTRUCTIVE_MEMBERSHIP',deadBound='CONDITIONAL_BOUND',freshNotDead='INCOMPATIBLE_PREMISES')}
def baseline():
 p=ROOT.parent/'audit-history/aiplus-evidence-29725101.zip'
 k.require(k.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist(); prefix='aiplus-evidence-29725101/'
  k.require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 k.require(len(pairs)==len(sums)==225 and sums=={n:k.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']); k.require(len(r['source_sha256'])==712 and r['gate']=='APPROVAL BLOCKED','gate')
 for n,h in r['source_sha256'].items():
  if n not in f2.EXCEPT: k.require(k.sha((ROOT.parent/n).read_bytes())==h,'source drift '+n)
 return f

def review(f):
 g=json.loads(f['kdg3-graph.json']); inv=d.inventory(d.baseline())
 k.require(k.sha(f['kdg3-graph.json'])==f['kdg3-graph.sha256'].decode().strip(),'graph digest')
 k.require(set(g['stages'])==set(inv),'stages')
 old=json.loads(f['fnr2-review.json']); k.require(old['rows']==f2.review(f2.baseline())['rows'],'historical review drift')
 historical={r['theorem']:r for r in old['rows']}; rows=[]
 labels={'AIpp.'+ns+'.'+n:v for ns,ls in LABELS.items() for n,v in ls.items()}
 k.require(set(labels)=={n for s in d.EXTRA for n in inv[s]},'classification inventory')
 for s,roots in sorted(inv.items()):
  graph=g['stages'][s]; k.require(k.validate(graph['nodes'],roots)==graph,'graph '+s)
  for n,a in sorted(roots.items()):
   rows.append(dict(stage=s,theorem=n,axioms=a,historical=historical.get(n),review=labels.get(n,'UNREVIEWED'),universal_non_vacuity='OPEN'))
 k.require(len(rows)==227 and len(historical)==202 and len(labels)==25,'counts')
 return dict(rows=rows,inventory=227,historical_classified=30,new_classified=25,unreviewed=172,graph_sha256=k.sha(f['kdg3-graph.json']),production_approval='BLOCKED',universal_non_vacuity='OPEN')
def run(out):
 f=baseline(); r=review(f); g=json.loads(f['kdg3-graph.json'])
 k.require(subprocess.check_output(['lean','--version'],text=True).strip()==g['lean'],'Lean pin')
 witnesses={}
 for s in d.EXTRA:
  p=ROOT/'fnr3'/ (s+'.lean'); code=p.read_text()
  q=subprocess.run(['lean','--stdin'],input=d.source(s)+'\n'+code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300,cwd=ROOT)
  k.require(q.returncode==0 and not q.stdout.strip(),'witness '+s+'\n'+q.stdout)
  witnesses[s]=dict(sha256=k.sha(p.read_bytes()),examples=sum(l.startswith('example ') for l in code.splitlines()))
 r['witnesses']=witnesses; Path(out).write_bytes(k.canonical(r)); print('FNR3 scoped review PASS; 227 inventoried; 55 classified; 172 unreviewed; '+str(sum(v['examples'] for v in witnesses.values()))+' selected examples')
if __name__=='__main__': run(sys.argv[1])
