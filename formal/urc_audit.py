import hashlib,json,sys,subprocess,tempfile,zipfile
from pathlib import Path
import csg_audit as csg
import crc_audit as crc
ROOT=Path(__file__).resolve().parents[1]
PIN='b4ac8adaeefdf4687088cf46eae25bb6decbb9c511399c92f6a89746fb4b905e'
NAMES=['digitRender', 'renderFuelSound', 'rendererSound', 'rendererComplete', 'rendererCanonical', 'parserRenderer', 'rendererParser', 'rendererInjective', 'rendererNonempty', 'rendererZero', 'rendererUnique', 'nativeRendererBridge']
SOURCES=crc.SOURCES+['formal/urc/URC.lean']
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725115.zip'
 csg.require(csg.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  prefix='aiplus-evidence-29725115/'
  ns=z.namelist(); csg.require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
  pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
  csg.require(len(pairs)==270 and {n.removeprefix('./'):h for h,n in pairs}=={n:csg.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  report=json.loads(f['gate/report.json']); csg.require(report['gate']=='APPROVAL BLOCKED' and len(report['source_sha256'])==799,'gate')
  for n,h in report['source_sha256'].items():
   if n not in csg.EXCEPT: csg.require(csg.sha((ROOT/n).read_bytes())==h,'source drift '+n)
def expected(): return crc.expected()+['AIpp.URC.'+n for n in NAMES]
def audit(s): csg.require(s.splitlines()==[f"'{n}' does not depend on any axioms" for n in expected()]+['URC replay PASS'],'exact axiom audit')
def run(out):
 baseline(); v=subprocess.check_output(['lean','--version'],text=True); csg.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in SOURCES)
 code+=r'''
def main : IO Unit := do
 let values : List Nat := List.range 4097 ++ [4097, 9999, 10000, 999999999999999999999]
 for n in values do
   let s := toString n
   if AIpp.URC.render n != s.toList then throw (IO.userError "renderer mismatch")
   if AIpp.DCP.Pure.parseDigits s.toList 0 != some n then throw (IO.userError "decimal replay")
   if (n != 0) && (s.toList.head? == some '0') then throw (IO.userError "leading zero")
 IO.println "URC replay PASS"
'''
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'CRU.lean';p.write_text(code);q=subprocess.run(['lean','--run',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end='');csg.require(q.returncode==0 and not q.stderr,'Lean failure '+q.stderr);audit(q.stdout)
 Path(out).write_text(json.dumps(dict(theorems=NAMES,axiom_records=len(expected()),source_sha256={n:csg.sha((ROOT/n).read_bytes()) for n in SOURCES},replay_cases=4101,production_approval='BLOCKED'),indent=2)+'\n')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('URC baseline PASS')
 else: run(*sys.argv[1:])
