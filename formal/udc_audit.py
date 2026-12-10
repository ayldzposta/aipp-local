import json,sys,subprocess,tempfile,zipfile
from pathlib import Path
import urc_audit as urc
import csg_audit as csg
ROOT=Path(__file__).resolve().parents[1]
NAMES=['nativeDecomposition', 'nativeDigitCorrespondence', 'nativeSpellingSound', 'nativeRendererUniversal', 'nativeRendererComplete', 'nativeRendererCanonical', 'nativeParserRoundtrip', 'nativeCanonicalRoundtrip', 'nativeRendererInjective', 'nativeRendererNonempty', 'nativeRendererZero', 'nativeLeadingZeroReject']
SOURCES=urc.SOURCES+['formal/udc/UDC.lean']
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725116.zip'
 csg.require(csg.sha(p.read_bytes())=='7a2ddd242e9e12ffcf1ff701831e9b551b96688311804e3c18958cd70d437853','pin')
 with zipfile.ZipFile(p) as z:
  csg.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
  pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
  csg.require(len(pairs)==278 and {n.removeprefix('./'):h for h,n in pairs}=={n:csg.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  r=json.loads(f['gate/report.json']); csg.require(len(r['source_sha256'])==811 and r['gate']=='APPROVAL BLOCKED','gate')
  for n,h in r['source_sha256'].items():
   if n not in csg.EXCEPT: csg.require(csg.sha((ROOT/n).read_bytes())==h,'source drift '+n)
def audit(s):
 expected=urc.expected()+['AIpp.UDC.'+n for n in NAMES]
 csg.require(s.splitlines()==[f"'{n}' does not depend on any axioms" for n in expected]+['UDC replay PASS'],'strict axiom audit')
def run(out):
 baseline(); v=subprocess.check_output(['lean','--version'],text=True); csg.require('4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in SOURCES)
 code+="""
def main : IO Unit := do
 let values : List Nat := List.range 4097 ++ [4097,9999,10000,999999999999999999999]
 for n in values do
   if AIpp.URC.render n != (toString n).toList then throw (IO.userError "UDC mismatch")
 IO.println "UDC replay PASS"
"""
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'UDC.lean';p.write_text(code);q=subprocess.run(['lean','--run',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end='');print(q.stderr,end='',file=sys.stderr);csg.require(q.returncode==0 and not q.stderr,'Lean failure');audit(q.stdout)
 Path(out).write_text(json.dumps({'axiom_records':124,'source_sha256':{n:csg.sha((ROOT/n).read_bytes()) for n in SOURCES},'replay_cases':4101,'production_approval':'BLOCKED'},indent=2))
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();print('UDC baseline PASS')
 else: run(*sys.argv[1:])
