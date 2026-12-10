"""Pinned historical consolidation; no new production proof."""
import json,re,zipfile,sys
from collections import Counter
from pathlib import Path
import mcb_ecfr_assessment as prev
import ctr_fix1, atomic_gate
from approval import digest
ROOT=prev.ROOT; H=prev.H; require=prev.require
PIN='882ee329fa00d657531718db01ff44af306365d57ae1a90cd74f1fb36d27021a'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
def scope(m):
 require(m['production_approval']=='BLOCKED' and m['independent_approval'] is False and m['universal_correspondence']=='OPEN' and m['gaps_closed']==m['production_po_closed']==m['normative_promotion']==0,'scope')
def archive():
 p=ROOT/'audit-history/aiplus-evidence-2972591.zip'; require(H(p.read_bytes())==PIN,'archive pin')
 with zipfile.ZipFile(p) as z:
  prefix='aiplus-evidence-2972591/'
  require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())) and all(n.startswith(prefix) for n in z.namelist()),'archive structure')
  f={n[len(prefix):]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums)==191 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage'); return f
def theorem_rows(f):
 rows=[(n,s) for k,b in f.items() if k.endswith('-lean.log') for n,s in re.findall(r"^'([^']+)' (does not depend on any axioms|depends on axioms: \[[^\n]+\])$",b.decode(),re.M)]
 require(len(rows)==len(dict(rows))==202,'theorem inventory'); return dict(rows)
def binding(r,a):
 c=ROOT/'conformance'; load=lambda n:json.loads((c/n).read_text())
 from fac296 import history
 require(a['provenance']['historical_performance']==history(ROOT),'historical performance')
 return digest(dict(provenance=a['provenance'],criteria=atomic_gate.unique(load('ACCEPTANCE_CRITERIA.json')),mapping=atomic_gate.unique(load('CRITERION_LINKS.json')),inventory=atomic_gate.inventory(),scope=load('SCOPE_DECISIONS.json'),blockers=load('R1_BLOCKERS.json'),manifest=r['source_sha256']))
def run(out=None):
 prev.run(); f=archive(); load=lambda n:json.loads(f[n]); local=lambda n:json.loads((ROOT/'conformance'/n).read_text()); m=local('ECR10_2972592.json'); scope(m)
 a=load('REQUIREMENT_STATUS.json'); r=load('gate/report.json'); acc=local('MCB_ECFR_ACCEPTANCE_2972591.json')
 require(acc['evidence_sha256']==PIN and acc['baseline']=='ACCEPTED_SCOPED' and acc['production_approval']=='BLOCKED' and r['source_sha256']==acc['source_sha256'] and len(r['source_sha256'])==651,'acceptance')
 for n,h in r['source_sha256'].items():
  if n not in EXCEPT: require(H((ROOT/n).read_bytes())==h,'source drift '+n)
 ctr_fix1.check(r,a,1,2,local('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
 require(len(a['results'])==len({x['id'] for x in a['results']})==450 and Counter(x['status'] for x in a['results'])==a['counts'],'atomic rows')
 for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(f['gate/'+n])==a['provenance'][k],'provenance '+n)
 for k in ('version','platform','binary_sha256'): require(r[k]==a['provenance'][k],'provenance '+k)
 for n,h in a['provenance']['msrv_and_freeze_sha256'].items(): require(H(f[n])==h,'mode hash '+n)
 require(binding(r,a)==a['binding']==acc['atomic_binding'],'atomic binding')
 rows=theorem_rows(f); require(rows==m['theorem_axioms'] and sum(s=='does not depend on any axioms' for s in rows.values())==163 and all('sorryAx' not in s for s in rows.values()),'axioms')
 for n,count in [('mcb',300003),('mcb-mio',18),('mcb-ecfr',31)]:
  w=f[n+'-witness.tsv']; v=load(n+'-review.json'); require(len(w.splitlines())==v['rows']==count and H(w)==v['witness_sha256'],'witness '+n)
 for n in ('mcb','ftc','fts','mcb-mio','mcb-ecfr'):
  v=load(n+'-review.json'); require(v['production_approval']=='BLOCKED' and v['universal_correspondence']=='OPEN','review scope '+n)
  for k,h in v['sources'].items(): require(H((ROOT/k).read_bytes())==h,'review source '+k)
 with zipfile.ZipFile(ROOT/'audit-history/aiplus-evidence-2972590.zip') as z:
  for n in ('kdg-graph.json','fnr-review.json','fcr-review.json','ecr9-review.json','mcb-review.json','mcb-witness.tsv','ftc-review.json','fts-review.json','mcb-mio-review.json','mcb-mio-witness.tsv'): require(f[n]==z.read('aiplus-evidence-2972590/'+n),'continuity '+n)
 counts=[]
 for n in [k for k in f if k.startswith('msrv-') and k.endswith('.txt') or k.endswith('-tests.log') or k.endswith('-rust.log')]:
  matches=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',f[n].decode()); require(all(x[0]=='ok' and x[2]==x[3]=='0' for x in matches),'regression '+n); counts+=matches
 require(len(counts)==569 and sum(int(x[1]) for x in counts)==4038,'Rust totals')
 for n,c in [('conformance-tests.log',106),('formal-tests.log',56)]: require(re.search(r'Ran '+str(c)+r' tests? in ',f[n].decode()) and re.search(r'^OK$',f[n].decode(),re.M),'Python '+n)
 require(len(r['supplementary_atomic_evidence'])==56 and f['mcb-ecfr-full-verification.log'].decode().splitlines()[-1]=='FULL_EXIT_CODE=0','full gate')
 result=dict(theorems=202,axiom_free=163,axiom_dependent=39,kdg_covered=187,kdg_missing=15,fnr_classified=15,fcr_partial=12,atomic_binding_recomputed=True,atomic_binding=a['binding'],rust_executions=4038,source_inventory=651,production_approval='BLOCKED',independent_approval=False,universal_correspondence='OPEN',whole_run_soundness='OPEN',gaps_closed=0,production_po_closed=0,normative_promotion=0)
 if out: Path(out).write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
 print('ECR10 consolidation PASS; 202 theorem / 163 axiom-free; historical atomic binding recomputed; production BLOCKED')
if __name__=='__main__': run(sys.argv[1] if len(sys.argv)>1 else None)
