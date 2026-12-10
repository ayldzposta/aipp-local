"""IDG pinned predecessor and strict kernel audit; no native_decide."""
import hashlib,json,sys,subprocess,tempfile,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
PIN='39b377c6c46cd6494b10e997932bcf0596184f302e6f78e2630ec5c5a5301eb2'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
NAMES='digitComplete accumulatorComplete emptyReject canonicalSound boundPreserved rangeSound blocksSound boundedCertificate boundedNumericRoundtrip canonicalComplete'.split()
SOURCES=['formal/mlr/MLR.lean','formal/gld/GLD.lean','formal/dcp/DCP.lean','formal/idg/IDG.lean']
def sha(b): return hashlib.sha256(b).hexdigest()
def require(ok,msg):
 if not ok: raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725109.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725109/'
  require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
 require(len(pairs)==246 and {n.removeprefix('./'):h for h,n in pairs}=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']);require(r['gate']=='APPROVAL BLOCKED' and len(r['source_sha256'])==754,'gate')
 for n,h in r['source_sha256'].items():
  if n not in EXCEPT: require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f

def expected():
 from dcp_audit import PRIMITIVES,NAMES as DCP
 return ['AIpp.MLR.'+n for n in 'retirementLength stepMonotone runMonotone'.split()]+['AIpp.GLD.'+n for n in 'retireLength appendRun liftStep liftRun sweepBridge bridge connected'.split()]+['AIpp.DCP.Pure.'+n for n in PRIMITIVES+DCP]+['AIpp.IDG.'+n for n in NAMES]
def audit(output):
 require(output.splitlines()==[f"'{n}' does not depend on any axioms" for n in expected()]+['IDG replay PASS'],'exact axiom audit')
def run(out):
 baseline();v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in SOURCES)
 code+=r'''
def main : IO Unit := do
 for n in List.range 4097 do
   if AIpp.DCP.Pure.number (toString n) != some n then throw (IO.userError "numeric roundtrip")
 for s in ["", "00", "01", "0000", "-1", "+1", "4097", "999999999999999999999", " 1", "1 ", "1.0", "1a", "a1", "１２", "١٢", "1\t", "1\n"] do
   if (AIpp.DCP.Pure.number s).isSome then throw (IO.userError "numeric rejection")
 IO.println "IDG replay PASS"
'''
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'IDG.lean';p.write_text(code);q=subprocess.run(['lean','--run',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end='');require(q.returncode==0 and not q.stderr,'Lean failure '+q.stderr);audit(q.stdout)
 Path(out).write_text(json.dumps(dict(source_sha256={n:sha((ROOT/n).read_bytes()) for n in SOURCES},theorems=NAMES,axiom_records=len(expected()),numeric_cases=4097,numeric_negative=17,scope='bounded kernel reflection; independent relational grammar completeness direction; reverse grammar correspondence OPEN; production BLOCKED',production_approval='BLOCKED'),indent=2)+'\n')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('IDG baseline PASS; 246 hashes')
 else: run(*sys.argv[1:])
