import json,sys,subprocess,tempfile,zipfile
from pathlib import Path
import udc_audit as u
import udc_extended_audit as ext
import csg_audit as c
ROOT=u.ROOT
NAMES=['modelCorrespondence', 'i64Sound', 'u8Sound', 'i64Roundtrip', 'u8Roundtrip', 'modelCanonical', 'modelComplete', 'modelInjective', 'modelNonempty', 'modelZero', 'modelLeadingZeroReject', 'observedCorrespondence']
SOURCES=u.SOURCES+['formal/prc2/PRC2.lean']
PIN="7d6266f6c61bcb50325ccbb56e7e7df5ad283df9fd826cacb25d90e16f9f9992"
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725117.zip'
 c.require(c.sha(p.read_bytes())==PIN,'evidence pin')
 with zipfile.ZipFile(p) as z:
  c.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
  pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
  c.require(len(pairs)==285 and {n.removeprefix('./'):h for h,n in pairs}=={n:c.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  r=json.loads(f['gate/report.json']); c.require(len(r['source_sha256'])==822 and r['gate']=='APPROVAL BLOCKED','gate')
  for n,h in r['source_sha256'].items(): c.require(c.sha((ROOT/n).read_bytes())==h,'source drift '+n)
  ext.audit(f['udc-extended-lean.log'].decode().strip().removesuffix('\nUDC extended audit PASS'))
 print('PRC2 baseline PASS')
def run(out):
 baseline()
 v=subprocess.check_output(['lean','--version'],text=True); c.require('4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 c.require(subprocess.check_output(['rustc','--version'],text=True).startswith('rustc 1.75.0 '),'Rust pin')
 code='\n'.join((ROOT/n).read_text() for n in SOURCES)
 code+="""
def main : IO Unit := do
 let u8Values : List Nat := List.range 256
 for n in u8Values do
   IO.println ("u8\\t" ++ toString n ++ "\\t" ++ String.ofList (AIpp.PRC2.model n))
 let i64Values : List Nat := List.range 4197 ++ [4197,9999,10000,9223372036854775806,9223372036854775807]
 for n in i64Values do
   IO.println ("i64\\t" ++ toString n ++ "\\t" ++ String.ofList (AIpp.PRC2.model n))
"""
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'PRC2.lean';p.write_text(code.replace('String.ofList (AIpp.PRC2.model n)','(AIpp.PRC2.model n).asString'))
  q=subprocess.run(['lean','--run',str(p)],capture_output=True,text=True,timeout=600)
  print(q.stderr,end='',file=sys.stderr); c.require(q.returncode==0 and not q.stderr,'Lean failure '+q.stdout)
  lines=q.stdout.splitlines(); expected=u.urc.expected()+['AIpp.UDC.'+n for n in u.NAMES]+['AIpp.PRC2.'+n for n in NAMES]
  c.require(lines[:136]==[f"'{n}' does not depend on any axioms" for n in expected],'strict public audit')
  print('\n'.join(lines[:136]))
  exe=Path(t)/'probe';subprocess.run(['rustc','--edition=2021',str(ROOT/'formal/prc2/probe.rs'),'-o',str(exe)],check=True)
  rows=subprocess.check_output([str(exe)],text=True).splitlines()
  lean_rows=lines[136:]
  inventory=[('u8',n) for n in range(256)]+[('i64',n) for n in list(range(4198))+[9999,10000,9223372036854775806,9223372036854775807]]
  expected_rows=[f'{kind}\t{n}\t{n}' for kind,n in inventory]
  c.require(len(expected_rows)==4458 and len(set(inventory))==4458,'inventory integrity')
  for label,actual in [('Rust',rows),('Lean',lean_rows)]:
   print(f'{label} replay rows={len(actual)}; expected={len(expected_rows)}')
   c.require(len(actual)==len(expected_rows),f'{label} replay count mismatch')
   for i,(got,want) in enumerate(zip(actual,expected_rows)):
    c.require(got==want,f'{label} row {i}: expected {want!r}, got {got!r}')
  c.require(rows==lean_rows,'differential mismatch')
 Path(out).write_text(json.dumps(dict(axiom_records=136,replay_cases=4458,source_sha256={n:c.sha((ROOT/n).read_bytes()) for n in SOURCES+['formal/prc2/probe.rs','formal/prc2_audit.py']},production_approval='BLOCKED',rust_universal_correspondence='OPEN'),indent=2))
 print('PRC2 differential replay PASS; production correspondence OPEN')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline()
 else: run(sys.argv[1])
