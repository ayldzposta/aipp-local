import json,sys,subprocess,tempfile,zipfile,os
from pathlib import Path
import prc2_extended_audit as p
import csg_audit as c
ROOT=p.ROOT
PIN="470dbc37311b8d96e1b81aea1fd6813a768db7be8f9c098be4e5e38f6de69625"
NAMES=['interpreterModel', 'mirModel', 'pathsEqual', 'interpreterParse', 'mirParse', 'modelWitness', 'swapPaths', 'interpreterCanonical', 'mirCanonical', 'interpreterZero', 'mirZero', 'pathValueUnique']
SOURCES=p.a.SOURCES+['formal/prp/PRP.lean']
def baseline():
 zpath=ROOT/'audit-history/aiplus-evidence-29725118.zip'
 c.require(c.sha(zpath.read_bytes())==PIN,'evidence pin')
 with zipfile.ZipFile(zpath) as z:
  c.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
  pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
  c.require(len(pairs)==294 and {n.removeprefix('./'):h for h,n in pairs}=={n:c.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  r=json.loads(f['gate/report.json']); c.require(len(r['source_sha256'])==838 and r['gate']=='APPROVAL BLOCKED','gate')
  for n,h in r['source_sha256'].items(): c.require(c.sha((ROOT/n).read_bytes())==h,'source drift '+n)
  p.audit('\n'.join(l for l in f['prc2-extended-lean.log'].decode().splitlines() if l.startswith("'")))
  c.require(json.loads(f['prc2-review.json'])==json.loads((ROOT/'conformance/PRC2_PHASE_A_29725118.json').read_text()),'historical replay')
 p.baseline();p.binding();print('PRP baseline PASS')
def inventory(): return list(range(4198))+[9999,10000,9223372036854775806,9223372036854775807]
def compare(rows,lean):
 expected=[f'{n}\t{n}\t{n}' for n in inventory()]
 c.require(len(expected)==4202 and len(set(expected))==4202,'inventory')
 c.require(rows==expected,'production rows mismatch')
 c.require(lean==[f'{n}\t{n}' for n in inventory()],'Lean rows mismatch')
def run(out):
 baseline()
 with tempfile.TemporaryDirectory() as t:
  t=Path(t);p.replay(str(t/'historical.json'))
  code='\n'.join((ROOT/n).read_text() for n in SOURCES)
  code+='\ndef main : IO Unit := do\n let values : List Nat := List.range 4198 ++ [9999,10000,9223372036854775806,9223372036854775807]\n for n in values do\n   IO.println (toString n ++ "\\t" ++ (AIpp.PRC2.model n).asString)\n'
  f=t/'PRP.lean';f.write_text(code)
  q=subprocess.run(['lean','--run',str(f)],capture_output=True,text=True,timeout=600)
  c.require(q.returncode==0 and not q.stderr,'Lean failure '+q.stdout+q.stderr)
  lines=q.stdout.splitlines(); expected=p.public_records()+[f"'AIpp.PRP.{n}' does not depend on any axioms" for n in NAMES]
  c.require(lines[:148]==expected,'public audit');print('\n'.join(lines[:148]))
  witness=t/'paths.tsv';subprocess.run(['cargo','test','--locked','--offline','--test','prp29725119'],cwd=ROOT,env={**os.environ,'PRP_WITNESS_PATH':str(witness)},check=True,timeout=1800)
  compare(witness.read_text().splitlines(),lines[148:])
 Path(out).write_text(json.dumps(dict(public=148,production_cases=4202,historical_replay=4458,production_approval='BLOCKED',universal_rust_proof='OPEN',source_sha256={n:c.sha((ROOT/n).read_bytes()) for n in SOURCES+['tests/prp29725119.rs','formal/prp_audit.py']}),indent=2))
 print('PRP production replay PASS: 4202; historical replay PASS: 4458')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline()
 else: run(sys.argv[1])
