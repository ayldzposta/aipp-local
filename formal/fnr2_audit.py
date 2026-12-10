"""Scoped source-level inventory and selected Lean witnesses; not a vacuity decision procedure."""
import json,re,subprocess,sys,zipfile
from pathlib import Path
import kdg2_audit as d
import kdg_audit as k
ROOT=k.ROOT.parent
PIN='c96342f9e0c9c6b46bfd074a56722e0ac42ebd5e67008c0bf429ce28f961bd97'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972593.zip'; k.require(k.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  k.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 k.require(len(pairs)==len(sums)==199 and sums=={n:k.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'evidence hashes')
 r=json.loads(f['gate/report.json']); k.require(len(r['source_sha256'])==662,'source count')
 for n,h in r['source_sha256'].items():
  if n not in EXCEPT: k.require(k.sha((ROOT/n).read_bytes())==h,'source drift '+n)
 k.require(k.sha(f['kdg2-graph.json'])=='a4de167174e002b7e6af780c887cfa2c34b43d083dc0baf878fbc7383add0c67','graph pin')
 return f
# These labels are manual source reviews, not inferred semantic guarantees.
LABELS={'FTC.rowSound':'CONDITIONAL_CHECKER','FTC.tickSound':'CONSTRUCTIVE_TRANSITION','FTC.rejectSound':'CONSTRUCTIVE_TRANSITION','FTS.sound':'CONDITIONAL_CHECKER','FTS.complete':'CANONICAL_COMPLETENESS','FTS.canonicalLength':'UNIVERSAL_LENGTH','FTS.lengthSound':'CONDITIONAL_LENGTH','FTS.runSound':'CONDITIONAL_ABSTRACT_DRAIN','MCBMIO.sound':'FIXED_WITNESS_EQUALITY','MCBMIO.complete':'FIXED_WITNESS_ACCEPTANCE','MCBMIO.lengthSound':'FIXED_WITNESS_LENGTH','MCBECFR.dispatchLifo':'CONDITIONAL_TRANSITION','MCBECFR.dispatchPush':'CONDITIONAL_TRANSITION','MCBECFR.completePop':'CONDITIONAL_TRANSITION','MCBECFR.registerFresh':'CONDITIONAL_TRANSITION'}
def review(f):
 g=json.loads(f['kdg2-graph.json']); inv=d.inventory(); k.require(set(g['stages'])==set(inv),'stages')
 old={r['theorem']:r['review'] for r in json.loads(f['fnr-review.json'])['rows']}; rows=[]
 for stage,roots in sorted(inv.items()):
  graph=g['stages'][stage]; k.require(k.validate(graph['nodes'],roots)==graph,'graph '+stage)
  for name,ax in sorted(roots.items()):
   label=LABELS.get(name.removeprefix('AIpp.'),'UNREVIEWED')
   rows.append(dict(stage=stage,theorem=name,axioms=ax,historical_review=old.get(name,'NOT_IN_HISTORICAL_FNR'),new_review=label,universal_non_vacuity='OPEN'))
 k.require(len(rows)==202 and sum(r['new_review']!='UNREVIEWED' for r in rows)==15 and sum(v!='UNREVIEWED' for v in old.values())==15,'review coverage')
 return dict(rows=rows,inventory=202,historical_classified=15,new_classified=15,unreviewed=172,universal_non_vacuity='OPEN',production_approval='BLOCKED',graph_sha256=k.sha(f['kdg2-graph.json']))
def run(out):
 f=baseline(); result=review(f)
 version=subprocess.check_output(['lean','--version'],cwd=k.ROOT,text=True).strip(); k.require(version==json.loads(f['kdg2-graph.json'])['lean'],'Lean pin')
 for stage in d.EXTRA:
  code=d.source(stage)+'\n'+(k.ROOT/'fnr2'/ (stage+'.lean')).read_text()
  p=subprocess.run(['lean','--stdin'],cwd=k.ROOT,input=code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
  k.require(p.returncode==0 and not p.stdout.strip(),'witness '+stage+'\n'+p.stdout)
 result['selected_witness_examples']=12
 result['witness_sources']={p.name:k.sha(p.read_bytes()) for p in sorted((k.ROOT/'fnr2').glob('*.lean'))}
 Path(out).write_bytes(k.canonical(result)); print('FNR2 scoped review PASS; 202 inventoried; 30 classified; 172 unreviewed; 12 selected examples')
if __name__=='__main__': run(sys.argv[1])
