import json,subprocess,tempfile,sys
from pathlib import Path
import udc_audit as a
import urc_extended_audit as previous
import csg_audit as c
ROOT=a.ROOT
PRIVATE=['udcBoundedInduction', 'subAddConstructive', 'subAdd10', 'appendAssocConstructive', 'goArithmetic', 'nativeArithmetic', 'remainderBound', 'single', 'coreSound', 'accumulatorCorrespondence', 'appendNilConstructive']
def audit(s):
 lines=s.splitlines()
 c.require(len(lines)==145,'extended record count')
 previous.audit('\n'.join(lines[:122]))
 c.require(lines[122:133]==[f"'_private._stdin.0.AIpp.UDC.{n}' does not depend on any axioms" for n in PRIVATE],'UDC private records')
 c.require(lines[133:]==[f"'AIpp.UDC.{n}' does not depend on any axioms" for n in a.NAMES],'UDC public records')
def binding():
 review=json.loads((ROOT/'conformance/UDC_PHASE_A_29725117.json').read_text())
 hashes={n:c.sha((ROOT/n).read_bytes()) for n in a.SOURCES}
 c.require(review==dict(axiom_records=124,source_sha256=hashes,replay_cases=4101,production_approval='BLOCKED'),'Phase A binding')
 log=(ROOT/'conformance/UDC_PHASE_A_29725117.log').read_text().splitlines()
 records=[l for l in log if l.startswith("'AIpp.") or l=='UDC replay PASS']; a.audit('\n'.join(records))
 c.require(log[-2:]==['UDC_EXIT_CODE=0','PHASE_A=PASS'],'Phase A exit')
 return hashes
def run(out):
 a.baseline(); hashes=binding()
 v=subprocess.check_output(['lean','--version'],text=True); c.require('4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 code='\n'.join((ROOT/n).read_text() for n in a.SOURCES)
 for ns,names in [('CRE',previous.p.PRIVATE),('URC',previous.PRIVATE),('UDC',PRIVATE)]:
  marker='end AIpp.'+ns; c.require(code.count(marker)==1,'namespace marker')
  code=code.replace(marker,'\n'.join('#print axioms '+n for n in names)+'\n'+marker,1)
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'UDCExtended.lean';p.write_text(code);q=subprocess.run(['lean',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end='');c.require(q.returncode==0 and not q.stderr,'Lean extended failure '+q.stderr);audit(q.stdout)
 Path(out).write_text(json.dumps(dict(axiom_records=145,private=PRIVATE,source_sha256=hashes,production_approval='BLOCKED'),indent=2)+'\n')
 print('UDC extended audit PASS')
if __name__=='__main__': run(sys.argv[1])
