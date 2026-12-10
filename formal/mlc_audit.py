"""Pinned baseline and bounded Lean-side decoding of raw LRC rows."""
import hashlib,json,sys,subprocess,tempfile,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
PIN='522badba7ee07709f41d54257fa103623b5ba63216d67d84ece0b8d07c1a6e32'
NAMES='sound complete bridge runSound runComplete connected permanent fresh idempotent rejectionPreservation'.split()
def sha(b): return hashlib.sha256(b).hexdigest()
def require(ok,msg):
 if not ok: raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725106.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725106/'
  require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
 require(len(pairs)==240 and {n.removeprefix('./'):h for h,n in pairs}=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']);require(r['gate']=='APPROVAL BLOCKED' and len(r['source_sha256'])==739,'gate')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f

def bounded(raw):
 require(0<len(raw)<=1024 and raw.endswith(b'\n') and all(c==10 or 32<=c<=126 for c in raw),'bounded ASCII framing')
 return raw

def mutations(raw):
 rows=raw.splitlines(keepends=True)
 return [b''.join(rows[1:]),b''.join(rows[:2]+rows[3:]),raw.replace(b'A 1 0',b'A 1 2'),raw.replace(b'C 1 0 1',b'C 1 0 2'),raw.replace(b'A 3 -',b'A 2 -'),raw+b'A 3 -\n',raw.replace(b'A 0 -',b'A 00 -'),b''.join([rows[1],rows[0]]+rows[2:])]

def run(witness,out):
 f=baseline();raw=bounded(Path(witness).read_bytes());require(raw==f['lrc-witness.tsv'],'historical witness mismatch')
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 sources=['formal/mlr/MLR.lean','formal/lip99/LIP.lean','formal/mlc/MLC.lean']
 code='\n'.join((ROOT/n).read_text() for n in sources)
 code+='''\ndef main (args : List String) : IO Unit := do
  match args with
  | path :: bad =>
    let raw ← IO.FS.readFile path
    let rows := (raw.splitOn "\\n").dropLast
    unless AIpp.MLC.check rows do
      throw (IO.userError "MLC positive rejected")
    for p in bad do
      let b ← IO.FS.readFile p
      if AIpp.MLC.check ((b.splitOn "\\n").dropLast) then
        throw (IO.userError "MLC mutation accepted")
    IO.println "MLC typed replay PASS; 8 mutations rejected"
  | _ => throw (IO.userError "expected witness")
'''
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'MLC.lean';p.write_text(code);w=Path(t)/'w';w.write_bytes(raw);bad=[]
  for i,b in enumerate(mutations(raw)):
   q=Path(t)/str(i);q.write_bytes(bounded(b));bad.append(str(q))
  q=subprocess.run(['lean','--run',str(p),str(w),*bad],capture_output=True,text=True,timeout=120)
 print(q.stdout,end='');require(q.returncode==0 and not q.stderr,'Lean failure '+q.stderr)
 old=['AIpp.MLR.'+n for n in ['retirementLength','stepMonotone','runMonotone']]+['AIpp.LIP99.'+n for n in 'disjoint deadAppend retirePermanent stepPermanent runPermanent noResurrection conservation freshLive deadBound freshNotDead'.split()]
 expected=[f"'{n}' does not depend on any axioms" for n in old+['AIpp.MLC.'+n for n in NAMES]]+['MLC typed replay PASS; 8 mutations rejected']
 require(q.stdout.splitlines()==expected,'exact axiom audit')
 Path(out).write_text(json.dumps(dict(witness_sha256=sha(raw),sources={n:sha((ROOT/n).read_bytes()) for n in sources},theorems=NAMES,mutations=8,scope='finite LRC protocol; inferred retirement; universal correspondence OPEN',production_approval='BLOCKED'),indent=2)+'\n')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('MLC baseline PASS; 240 hashes')
 else: run(*sys.argv[1:])
