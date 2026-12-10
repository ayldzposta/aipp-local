import json, subprocess, tempfile, sys, zipfile
from pathlib import Path
import prc2_audit as a
import udc_extended_audit as e
import csg_audit as c
ROOT=a.ROOT

def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725117.zip'
 c.require(c.sha(p.read_bytes())==a.PIN,'evidence pin')
 with zipfile.ZipFile(p) as z:
  c.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
  pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
  c.require(len(pairs)==285 and {n.removeprefix('./'):h for h,n in pairs}=={n:c.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  report=json.loads(f['gate/report.json']); c.require(len(report['source_sha256'])==822 and report['gate']=='APPROVAL BLOCKED','gate')
  for n,h in report['source_sha256'].items():
   if n not in c.EXCEPT: c.require(c.sha((ROOT/n).read_bytes())==h,'source drift '+n)
  e.audit(f['udc-extended-lean.log'].decode().strip().removesuffix('\nUDC extended audit PASS'))
  acceptance=json.loads((ROOT/'formal/prc2/UDC_ACCEPTANCE.json').read_text())
  c.require(acceptance==dict(stage='UDC',status='ACCEPTED_SCOPED',evidence_sha256=a.PIN,public=124,extended=145,production='BLOCKED'),'UDC acceptance')
 print('PRC2 Phase B baseline PASS')

def public_records():
 return [f"'{n}' does not depend on any axioms" for n in a.u.urc.expected()+['AIpp.UDC.'+n for n in a.u.NAMES]+['AIpp.PRC2.'+n for n in a.NAMES]]

def audit(s):
 lines=s.splitlines(); c.require(len(lines)==157,'extended count'); e.audit('\n'.join(lines[:145])); c.require(lines[145:]==public_records()[124:],'PRC2 records')

def binding():
 hashes={n:c.sha((ROOT/n).read_bytes()) for n in a.SOURCES+['formal/prc2/probe.rs','formal/prc2_audit.py']}
 review=json.loads((ROOT/'conformance/PRC2_PHASE_A_29725118.json').read_text())
 c.require(review==dict(axiom_records=136,replay_cases=4458,source_sha256=hashes,production_approval='BLOCKED',rust_universal_correspondence='OPEN'),'Phase A binding')
 log=(ROOT/'conformance/PRC2_PHASE_A_29725118.log').read_text().splitlines()
 c.require([l for l in log if l.startswith("'AIpp.")]==public_records(),'Phase A records')
 c.require(log[-5:]==['Rust replay rows=4458; expected=4458','Lean replay rows=4458; expected=4458','PRC2 differential replay PASS; production correspondence OPEN','PRC2_EXIT_CODE=0','PHASE_A=PASS'],'Phase A exit')
 return hashes

def replay(out):
 baseline(); binding(); a.baseline=baseline; a.run(out)
 c.require(json.loads(Path(out).read_text())==json.loads((ROOT/'conformance/PRC2_PHASE_A_29725118.json').read_text()),'fresh replay binding')

def run(out):
 baseline(); hashes=binding()
 v=subprocess.check_output(['lean','--version'],text=True); c.require('4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in a.SOURCES)
 for ns,names in [('CRE',e.previous.p.PRIVATE),('URC',e.previous.PRIVATE),('UDC',e.PRIVATE)]:
  marker='end AIpp.'+ns; c.require(code.count(marker)==1,'namespace marker'); code=code.replace(marker,'\n'.join('#print axioms '+n for n in names)+'\n'+marker,1)
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'PRC2Extended.lean';p.write_text(code);q=subprocess.run(['lean',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end=''); c.require(q.returncode==0 and not q.stderr,'Lean extended failure '+q.stderr);audit(q.stdout)
 Path(out).write_text(json.dumps(dict(axiom_records=157,source_sha256=hashes,production_approval='BLOCKED',rust_universal_correspondence='OPEN'),indent=2)+'\n')
 print('PRC2 extended audit PASS')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']: baseline();binding()
 elif sys.argv[1]=='replay': replay(sys.argv[2])
 else: run(sys.argv[1])
