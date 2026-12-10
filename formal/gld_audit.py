"""Pinned baseline and bounded Lean-side decoding of raw LRC rows."""
import hashlib,json,sys,subprocess,tempfile,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
PIN='8497a118c4d9d861e53894aa322d84d766c22395dfcd7bd8c35c03f8d15e0d16'
def sha(b): return hashlib.sha256(b).hexdigest()
def require(ok,msg):
 if not ok: raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725107.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725107/'
  require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
 require(len(pairs)==242 and {n.removeprefix('./'):h for h,n in pairs}=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']);require(r['gate']=='APPROVAL BLOCKED' and len(r['source_sha256'])==744,'gate')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f

def bounded(raw):
 require(0<len(raw)<=16384 and raw.endswith(b'\n') and all(c==10 or 32<=c<=126 for c in raw),'framing')
 rows=raw.splitlines();require(len(rows)<=256 and all(0<len(x)<=256 for x in rows),'row bounds')
 return raw

def run(witness,out):
 f=baseline();raw=bounded(Path(witness).read_bytes());require(raw==f['lrc-witness.tsv'],'historical witness')
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 sources=['formal/mlr/MLR.lean','formal/gld/GLD.lean']
 code='\n'.join((ROOT/n).read_text() for n in sources)
 code+=r''' 
def main (args : List String) : IO Unit := do
 for p in args do
   let raw ← IO.FS.readFile p
   let rows := (raw.splitOn "\n").dropLast
   let ok := (AIpp.GLD.check rows).isSome
   if ok != (!p.endsWith ".bad") then throw (IO.userError ("unexpected result: " ++ p))
 IO.println "GLD replay PASS"
'''
 positives=[raw,b'A 0 -\nA 1 0\nC - -\nA 2 -\n',b'A 0 -\nC 0 0\nC 0 0\n']
 negatives=[b'A 00 -\n',b'A 1 -\n',b'A 0 0\n',b'A 0 -\nC - -\nA 1 0\n',b'A 0 -\nC 0 -\n',b'A 4097 -\n',b'A 0  -\n',b'A 0 -\nC - 1\n']
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'GLD.lean';p.write_text(code);args=[]
  for i,b in enumerate(positives+negatives):
   q=Path(t)/(str(i)+('.bad' if i>=len(positives) else '.ok'));q.write_bytes(bounded(b));args.append(str(q))
  q=subprocess.run(['lean','--run',str(p),*args],capture_output=True,text=True,timeout=120)
 print(q.stdout,end='');require(q.returncode==0 and not q.stderr,'Lean failure '+q.stderr)
 names=['AIpp.MLR.'+n for n in ['retirementLength','stepMonotone','runMonotone']]+['AIpp.GLD.'+n for n in 'retireLength appendRun liftStep liftRun sweepBridge bridge connected'.split()]
 require(q.stdout.splitlines()==[f"'{n}' does not depend on any axioms" for n in names]+['GLD replay PASS'],'exact axiom audit')
 Path(out).write_text(json.dumps(dict(witness_sha256=sha(raw),theorems=names[3:],positive=3,negative=8,scope='structural survivors; single root wire format; decoder proofs OPEN; universal correspondence OPEN',production_approval='BLOCKED'),indent=2)+'\n')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('GLD baseline PASS; 242 hashes')
 else: run(*sys.argv[1:])
