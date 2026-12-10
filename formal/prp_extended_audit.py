import json, subprocess, tempfile, sys, zipfile
from pathlib import Path
import prp_audit as a
import prc2_extended_audit as p
import csg_audit as c
ROOT=a.ROOT

def public_records():
 return p.public_records()+[f"'AIpp.PRP.{n}' does not depend on any axioms" for n in a.NAMES]

def audit(s):
 lines=s.splitlines();c.require(len(lines)==169,'extended count');p.audit('\n'.join(lines[:157]));c.require(lines[157:]==public_records()[136:],'PRP records')

def binding():
 hashes={n:c.sha((ROOT/n).read_bytes()) for n in a.SOURCES+['tests/prp29725119.rs','formal/prp_audit.py']}
 review=json.loads((ROOT/'conformance/PRP_PHASE_A_29725119.json').read_text())
 c.require(review==dict(public=148,production_cases=4202,historical_replay=4458,production_approval='BLOCKED',universal_rust_proof='OPEN',source_sha256=hashes),'Phase A binding')
 log=(ROOT/'conformance/PRP_PHASE_A_29725119.log').read_text().splitlines()
 records=[l.split(' does not depend on any axioms')[0]+' does not depend on any axioms' for l in log if l.startswith("'AIpp.") and ' does not depend on any axioms' in l]
 c.require(records==p.public_records()+public_records(),'Phase A records')
 c.require([l for l in log if l.strip()][-3:]==['PRP production replay PASS: 4202; historical replay PASS: 4458','PRP_EXIT_CODE=0','PHASE_A=PASS'],'Phase A exit')
 return hashes

def baseline():
 zpath=ROOT/'audit-history/aiplus-evidence-29725118.zip'
 c.require(c.sha(zpath.read_bytes())==a.PIN,'evidence pin')
 with zipfile.ZipFile(zpath) as z:
  c.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
  pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
  c.require(len(pairs)==294 and {n.removeprefix('./'):h for h,n in pairs}=={n:c.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
  r=json.loads(f['gate/report.json']);c.require(len(r['source_sha256'])==838 and r['gate']=='APPROVAL BLOCKED','gate')
  for n,h in r['source_sha256'].items():
   if n not in c.EXCEPT:c.require(c.sha((ROOT/n).read_bytes())==h,'source drift '+n)
  p.audit('\n'.join(l for l in f['prc2-extended-lean.log'].decode().splitlines() if l.startswith("'")))
  c.require(json.loads(f['prc2-review.json'])==json.loads((ROOT/'conformance/PRC2_PHASE_A_29725118.json').read_text()),'historical replay')
 p.baseline();p.binding();binding();print('PRP Phase B baseline PASS')

def replay(out):
 baseline();a.baseline=baseline;a.run(out)
 c.require(json.loads(Path(out).read_text())==json.loads((ROOT/'conformance/PRP_PHASE_A_29725119.json').read_text()),'fresh replay binding')

def run(out):
 baseline();hashes=binding()
 v=subprocess.check_output(['lean','--version'],text=True);c.require('4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in a.SOURCES)
 for ns,names in [('CRE',p.e.previous.p.PRIVATE),('URC',p.e.previous.PRIVATE),('UDC',p.e.PRIVATE)]:
  marker='end AIpp.'+ns;c.require(code.count(marker)==1,'namespace marker');code=code.replace(marker,'\n'.join('#print axioms '+n for n in names)+'\n'+marker,1)
 with tempfile.TemporaryDirectory() as t:
  f=Path(t)/'PRPExtended.lean';f.write_text(code);q=subprocess.run(['lean',str(f)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end='');c.require(q.returncode==0 and not q.stderr,'Lean extended failure '+q.stderr);audit(q.stdout)
 Path(out).write_text(json.dumps(dict(axiom_records=169,source_sha256=hashes,production_approval='BLOCKED',universal_rust_proof='OPEN'),indent=2)+'\n');print('PRP extended audit PASS')
if __name__=='__main__':
 if sys.argv[1:]==['baseline']:baseline()
 elif sys.argv[1]=='replay':replay(sys.argv[2])
 else:run(sys.argv[1])
