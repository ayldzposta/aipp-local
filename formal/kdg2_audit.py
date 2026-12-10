"""Extend the historical extractor without changing its serialized graph."""
import json,re,subprocess,sys,zipfile
from pathlib import Path
import kdg_audit as k
ROOT=k.ROOT
PIN='60ea8642b25aeaa8f196104c7b7442aa0cf1a35f4f9f5887f41a7f03a2cb12ce'
EXTRA={'ftc':('ftc/FTC.lean','FTC',3),'fts':('fts/FTS.lean','FTS',5),'mcb_mio':('mcb_mio/MCBMIO.lean','MCBMIO',3),'mcb_ecfr':('mcb_ecfr/MCBECFR.lean','MCBECFR',4)}
def baseline():
 p=ROOT.parent/'audit-history/aiplus-evidence-2972592.zip'
 k.require(k.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  prefix='aiplus-evidence-2972592/'
  k.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n[len(prefix):]:z.read(n) for n in z.namelist() if n.startswith(prefix) and not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 k.require(len(pairs)==len(sums)==195 and sums=={n:k.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'evidence hashes')
 r=json.loads(f['gate/report.json'])
 k.require(len(r['source_sha256'])==657,'baseline inventory')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: k.require(k.sha((ROOT.parent/n).read_bytes())==h,'source drift '+n)
 return f

def inventory():
 old=k.inventory(); rows=json.loads((ROOT.parent/'conformance/ECR10_2972592.json').read_text())['theorem_axioms']; out=dict(old)
 for s,(path,ns,count) in EXTRA.items():
  names=re.findall(r'^#print axioms (AIpp\.'+ns+r'\.\w+)$',(ROOT/path).read_text(),re.M)
  k.require(len(names)==len(set(names))==count,'new roots '+s)
  out[s]={n:[] for n in names}
 flat=[(n,a) for stage in out.values() for n,a in stage.items()]
 k.require(len(flat)==len(dict(flat))==202 and sum(not a for n,a in flat)==163,'combined inventory')
 expected={n:'does not depend on any axioms' if not a else 'depends on axioms: ['+', '.join(a)+']' for n,a in flat}
 # Compare sets, not order of printed axioms.
 def normalize(s): return sorted(s.split('[',1)[1][:-1].split(', ')) if s.startswith('depends on axioms: [') else [] if s=='does not depend on any axioms' else None
 k.require(set(rows)==set(expected) and all(normalize(rows[n])==normalize(expected[n]) for n in rows),'ECR10 axiom inventory')
 return out

def source(s):
 path=EXTRA[s][0]; code=(ROOT/path).read_text()
 if s=='ftc': code=(ROOT/'RTR.lean').read_text()+'\n'+code
 if s=='fts': code=(ROOT/'RTR.lean').read_text()+'\n'+(ROOT/'ftc/FTC.lean').read_text().split('\ndef main ',1)[0]+'\n'+code
 return '\n'.join(l for l in code.splitlines() if not l.startswith('#print axioms '))

def extract(f):
 inv=inventory(); historical=k.extract(); k.require(k.canonical(historical)==f['kdg-graph.json'],'historical graph drift')
 stages=dict(historical['stages'])
 for s in EXTRA:
  expected=inv[s]; names=', '.join(json.dumps(n)+'.toName' for n in sorted(expected))
  code='import Lean\n'+source(s)+'\n'+(ROOT/'KDG.lean').read_text()+'\nrun_cmd do\n  let env ← Lean.getEnv\n  liftM <| AIpp.KDG.walk env ['+names+'] {}\n'
  p=subprocess.run(['lean','--stdin'],cwd=ROOT,input=code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
  k.require(p.returncode==0,'Lean extraction '+s+'\n'+p.stdout)
  stages[s]=k.validate(k.parse(p.stdout),expected)
 paths=['RTR.lean','KDG.lean','kdg_audit.py','kdg2_audit.py']+[v[0] for v in EXTRA.values()]
 return dict(schema=2,lean=historical['lean'],historical_sha256=k.sha(f['kdg-graph.json']),sources={n:k.sha((ROOT/n).read_bytes()) for n in paths},historical_sources=historical['sources'],stages=stages,production_approval='BLOCKED',independent_extraction=False)

def main(out):
 f=baseline(); first=k.canonical(extract(f)); second=k.canonical(extract(f)); k.compare(first,second)
 p=Path(out); p.write_bytes(first); p.with_suffix('.sha256').write_text(k.sha(first)+'\n')
 print('KDG2 strict audit: 202 roots; historical graph exact; fresh replay exact; SHA256='+k.sha(first))
if __name__=='__main__':
 k.require(len(sys.argv)==2,'usage: kdg2_audit.py OUTPUT.json'); main(sys.argv[1])
