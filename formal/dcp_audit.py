"""Pinned baseline and bounded Lean-side decoding of raw LRC rows."""
import hashlib,json,sys,subprocess,tempfile,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
PIN='de76919a311610dcffcb6aa07a2fe44b1dad14caa0554460827933e844dcb2db'
def sha(b): return hashlib.sha256(b).hexdigest()
def require(ok,msg):
 if not ok: raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725108.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725108/'
  require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
 require(len(pairs)==244 and {n.removeprefix('./'):h for h,n in pairs}=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 r=json.loads(f['gate/report.json']);require(r['gate']=='APPROVAL BLOCKED' and len(r['source_sha256'])==749,'gate')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f

from gld_audit import bounded
PRIMITIVES = 'digit parseDigits pureToNat splitChars pureSplit number numbers refs parse decode decodeRows NumericWire Compatible'.split()
NAMES = ['numericSound','numericComplete','canonicality','roundtrip','sequenceRoundtrip']
def run(witness,out):
 f=baseline();raw=bounded(Path(witness).read_bytes());require(raw==f['lrc-witness.tsv'],'historical witness')
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 sources=['formal/mlr/MLR.lean','formal/gld/GLD.lean','formal/dcp/DCP.lean']
 code='\n'.join((ROOT/n).read_text() for n in sources)
 code+=r''' 
def main (args : List String) : IO Unit := do
 for n in List.range 4097 do
   if AIpp.DCP.Pure.number (toString n) != some n then throw (IO.userError "numeric roundtrip")
 for s in ["", "00", "01", "-1", "+1", "4097", " 1", "1 ", "1.0"] do
   if (AIpp.DCP.Pure.number s).isSome then throw (IO.userError "numeric rejection")
 for s in ["A 0 -", "A 4096 0 1", "C - -", "C 1 0 1"] do
   match AIpp.DCP.Pure.decode s with
   | none => throw (IO.userError "row positive")
   | some e => if AIpp.GLD.encode e != s then throw (IO.userError "row canonicality")
 for s in ["A 00 -", "A 0  -", "A 0", "C 0", "C 0 - ", "A 4097 -", "X 0 -"] do
   if (AIpp.DCP.Pure.decode s).isSome then throw (IO.userError "row rejection")
 -- Compare full decoded values, not only acceptance.
 for n in List.range 4097 do
   let s := toString n
   if AIpp.DCP.Pure.number s != AIpp.GLD.number s then throw (IO.userError "numeric differential")
 for s in ["", "00", "01", "-1", "+1", "4097", " 1", "1 ", "1.0"] do
   if AIpp.DCP.Pure.number s != AIpp.GLD.number s then throw (IO.userError "negative differential")
 for s in ["A 0 -", "A 4096 0 1", "C - -", "C 1 0 1", "A 00 -", "A 0  -", "A 0", "C 0", "C 0 - ", "A 4097 -", "X 0 -", "", " A 0 -", "A 0 - ", "C 1 1 1", "A 1 0 0", "A\t0 -", "A ０ -"] do
   if AIpp.DCP.Pure.decode s != AIpp.GLD.decode s then throw (IO.userError "row differential")
 for p in args do
   let raw ← IO.FS.readFile p
   let rows := (raw.splitOn "\n").dropLast
   if AIpp.DCP.Pure.decodeRows rows != AIpp.GLD.decodeRows rows then throw (IO.userError "sequence differential")
   match (AIpp.DCP.Pure.decodeRows rows >>= AIpp.GLD.replay []) with
   | some [.live, .live, .retired, .live] => pure ()
   | _ => throw (IO.userError "pure final state")
   if !(AIpp.GLD.check ((raw.splitOn "\n").dropLast)).isSome then throw (IO.userError "historical replay")
 IO.println "DCP replay PASS"
'''
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'DCP.lean';p.write_text(code);w=Path(t)/'witness.tsv';w.write_bytes(raw)
  q=subprocess.run(['lean','--run',str(p),str(w)],capture_output=True,text=True,timeout=120)
 print(q.stdout,end='');require(q.returncode==0 and not q.stderr,'Lean failure '+q.stderr)
 names=['AIpp.MLR.'+n for n in ['retirementLength','stepMonotone','runMonotone']]+['AIpp.GLD.'+n for n in 'retireLength appendRun liftStep liftRun sweepBridge bridge connected'.split()]+['AIpp.DCP.Pure.'+n for n in PRIMITIVES+NAMES]
 require(q.stdout.splitlines()==[f"'{n}' does not depend on any axioms" for n in names]+['DCP replay PASS'],'exact axiom audit')
 Path(out).write_text(json.dumps(dict(witness_sha256=sha(raw),source_sha256={n:sha((ROOT/n).read_bytes()) for n in sources},theorems=names[-5:],primitive_names=PRIMITIVES,differential_numeric=4106,differential_rows=18,differential_sequences=1,numeric_cases=4097,numeric_negative=9,row_positive=4,row_negative=7,scope='pure decoder conditional parser compatibility; historical semantic equivalence OPEN; independent row grammar OPEN; universal correspondence OPEN',production_approval='BLOCKED'),indent=2)+'\n')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('DCP baseline PASS; 244 hashes')
 else: run(*sys.argv[1:])
