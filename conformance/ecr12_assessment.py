"""Consolidate recorded evidence; never grant production approval."""
import hashlib,json,re,sys,zipfile
from collections import Counter
from pathlib import Path
import ecr10_assessment as old
ROOT=Path(__file__).resolve().parents[1]
PIN='c47adb71c5dcb656d44e758bd3cd7301819871a51ec4afa7bd7388ef17775dfa'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
def H(b): return hashlib.sha256(b).hexdigest()
def require(x,msg):
 if not x: raise ValueError(msg)
def archive():
 p=ROOT/'audit-history/aiplus-evidence-29725104.zip';require(H(p.read_bytes())==PIN,'pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725104/'
  require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums)==234 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest');return f
def review(f):
 load=lambda n:json.loads(f[n]);r=load('gate/report.json');a=load('REQUIREMENT_STATUS.json')
 require(len(r['source_sha256'])==731,'inventory')
 for n,h in r['source_sha256'].items():
  if n not in EXCEPT:require(H((ROOT/n).read_bytes())==h,'source '+n)
 require(r['gate']=='APPROVAL BLOCKED' and Counter(x['status'] for x in r['results'])=={'PASS':298},'functional')
 require(len(a['results'])==len({x['id'] for x in a['results']})==450 and Counter(x['status'] for x in a['results'])==a['counts']=={'BLOCKED':22,'PARTIAL':43,'SCOPE REVIEW':380,'NOT RUN':5},'atomic')
 require(old.binding(r,a)==a['binding'],'atomic binding')
 rows={}
 for k,b in f.items():
  if k.endswith('-lean.log'):
   for n,s in re.findall(r"^'([^']+)' (does not depend on any axioms|depends on axioms: \[[^\n]+\])$",b.decode(),re.M):
    require(n not in rows or rows[n]==s,'axiom conflict '+n);rows[n]=s
 require(rows.pop('lcp98Witness',None)=='does not depend on any axioms','generated run')
 require(rows.pop('lrcWitness',None)=='does not depend on any axioms','LRC generated run')
 require(len(rows)==227 and sum(s=='does not depend on any axioms' for s in rows.values())==185 and all('sorryAx' not in s for s in rows.values()),'theorems')
 roots={n:v for g in load('kdg3-graph.json')['stages'].values() for n,v in g['roots'].items()}
 require(len(roots)==227 and set(roots)<=set(rows),'KDG coverage')
 for n,v in roots.items():
  expected=[] if rows[n]=='does not depend on any axioms' else rows[n].split('[')[1].rstrip(']').split(', ')
  require(set(v['axioms'])==set(expected),'KDG axioms '+n)
 fnr={x['theorem'] for x in load('fnr3-review.json')['rows'] if x['review']!='UNREVIEWED' or x.get('historical',{}).get('historical_review','UNREVIEWED')!='UNREVIEWED' or x.get('historical',{}).get('new_review','UNREVIEWED')!='UNREVIEWED'}
 fcr={x['theorem'] for x in load('fcr2-review.json')['rows'] if x['correspondence']['status']=='PARTIAL_MAPPING'}
 require(len(fnr)==55 and len(fcr)==43 and (fnr|fcr)<=set(rows),'review coverage')
 rust=[x for k,b in f.items() if (k.startswith('msrv-') and k.endswith('.txt') or k.endswith('-tests.log') or k.endswith('-rust.log')) for x in re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',b.decode())]
 require(len(rust)==593 and sum(int(x[1]) for x in rust)==4062 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rust),'Rust')
 for k,c in [('conformance-tests.log',117),('formal-tests.log',96)]:require(re.search(r'Ran '+str(c)+r' tests? in ',f[k].decode()) and re.search(r'^OK$',f[k].decode(),re.M),'Python '+k)
 sys.path.insert(0,str(ROOT/'formal'));import lcp98_audit,lip99_audit
 raw=f['mlr-witness.tsv'];generated,n=lcp98_audit.generate(raw);v=load('lcp98-review.json')
 require(n==v['primitive_steps']==11 and H(raw)==v['witness_sha256'] and H(generated.encode())==v['generated_sha256'] and generated.encode()==f['lcp98-review.lean'],'generated proof')
 lip=load('lip99-review.json');source=(ROOT/'formal/mlr/MLR.lean').read_text()+'\n'+(ROOT/'formal/lip99/LIP.lean').read_text();require(H(source.encode())==lip['source_sha256'],'LIP source')
 import lrc_audit
 raw2=f['lrc-witness.tsv'];g2=lrc_audit.generate(raw2);v2=load('lrc-review.json')
 require(len(lrc_audit.replay(raw2))==v2['primitive_steps']==5 and v2['collection_records']==2 and v2['unchanged_collections']==1 and H(raw2)==v2['witness_sha256'] and H(g2.encode())==v2['generated_sha256'] and g2.encode()==f['lrc-review.lean'],'LRC generated proof')
 require(H(f['kdg3-graph.json'])=='56b775a2c8a01d3b75bf3fca8fa7738f460089c9a7f40736efb17eef1cef9647','graph pin')
 for name in ('fnr3-review.json','fcr2-review.json'):
  q=load(name); rr=q['rows'];require(len(rr)==227 and {x['theorem'] for x in rr}==set(roots),'review inventory '+name)
  require(all(set(x['axioms'])==set(roots[x['theorem']]['axioms']) for x in rr),'review axioms '+name)
  require(q['production_approval']=='BLOCKED','review approval')
 require(load('fnr3-review.json')['universal_non_vacuity']=='OPEN' and load('fcr2-review.json')['mechanized_linkage']=='OPEN','open linkage')
 require(all(load('fcr2-review.json')[k]==0 for k in ('gaps_closed','production_po_closed','normative_promotion')),'closure')
 blockers=json.loads((ROOT/'conformance/R1_BLOCKERS.json').read_text());require(len(blockers)==10 and all(x['status'] in ('OPEN','OWNER_APPROVED_TECHNICAL_PENDING') for x in blockers),'blockers')
 return dict(theorems=rows,static_total=227,axiom_free=185,axiom_dependent=42,kdg_covered=227,kdg_missing=sorted(set(rows)-set(roots)),fnr_classified=sorted(fnr),fcr_partial=sorted(fcr),rust_groups=593,rust_executions=4062,python_tests=213,atomic_counts=a['counts'],atomic_binding=a['binding'],blockers=blockers,generated_steps=n,generated_run=1,lrc_generated_steps=5,lrc_generated_run=1,lrc_witness_sha256=H(raw2),lrc_generated_sha256=H(g2.encode()),production_approval='BLOCKED',gaps_closed=0,production_po_closed=0,normative_promotion=0,scope='recorded evidence; no independent kernel or runtime execution')
def run(out=None):
 result=review(archive())
 if out:Path(out).write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
 print('ECR12 consolidation PASS; 227 static theorem / 185 axiom-free; production BLOCKED')
if __name__=='__main__':run(*sys.argv[1:])
