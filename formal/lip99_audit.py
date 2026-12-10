import json,sys,subprocess,zipfile
from pathlib import Path
import mlr_audit as m
ROOT=m.ROOT
PIN="07dd14f192271886099c3f6b105bd95a0c4adfae6dcfea54eb41e404dba3d65a"
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972598.zip';m.require(m.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  m.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 m.require(len(pairs)==len(sums) and sums=={n:m.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 hashes=json.loads(f['gate/report.json'])['source_sha256'];m.require(len(hashes)==698,'inventory')
 for n,h in hashes.items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:m.require(m.sha((ROOT/n).read_bytes())==h,'drift '+n)
 return f

NAMES="disjoint deadAppend retirePermanent stepPermanent runPermanent noResurrection conservation freshLive deadBound freshNotDead".split()
def audit(log):
 names=['AIpp.MLR.'+n for n in ('retirementLength','stepMonotone','runMonotone')]+['AIpp.LIP99.'+n for n in NAMES]
 m.require(sorted(log.splitlines())==sorted(f"'{n}' does not depend on any axioms" for n in names),'exact axioms')
def run(out):
 baseline();v=subprocess.check_output(['lean','--version'],text=True);m.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 source=(ROOT/'formal/mlr/MLR.lean').read_text()+'\n'+(ROOT/'formal/lip99/LIP.lean').read_text()
 p=subprocess.run(['lean','--stdin'],input=source,text=True,capture_output=True,timeout=120);print(p.stdout,end='');m.require(p.returncode==0 and not p.stderr,'Lean failure '+p.stderr);audit(p.stdout)
 Path(out).write_text(json.dumps({'theorems':NAMES,'source_sha256':m.sha(source.encode()),'scope':'abstract MLR only; runtime correspondence open'},indent=2)+'\n');print('LIP invariant audit PASS')
if __name__=='__main__':run(*sys.argv[1:])
