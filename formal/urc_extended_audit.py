import json,re,subprocess,tempfile,sys
from pathlib import Path
import urc_audit as a
import cre_private_audit as p
import crc_extended_audit as previous
PRIVATE=["singleDigit","Split10","carryStep","nextBound","splitStep","splitFallback","split10"]
import csg_audit as c
ROOT=a.ROOT

def audit(s):
 lines=s.splitlines()
 c.require(len(lines)==122,'extended record count')
 previous.audit('\n'.join(lines[:103]))
 c.require(lines[103:110]==[f"'_private._stdin.0.AIpp.URC.{n}' does not depend on any axioms" for n in PRIVATE],'URC private exact records')
 c.require(lines[110:]==[f"'{n}' does not depend on any axioms" for n in a.expected()[100:]],'URC public exact records')

def run(out):
 a.baseline()
 v=subprocess.check_output(['lean','--version'],text=True)
 c.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 review=json.loads((ROOT/'conformance/URC_PHASE_A_29725116.json').read_text())
 hashes={n:c.sha((ROOT/n).read_bytes()) for n in a.SOURCES}
 c.require(review['source_sha256']==hashes and review['theorems']==a.NAMES and review['axiom_records']==112 and review['replay_cases']==4101 and review['production_approval']=='BLOCKED','Phase A binding')
 code='\n'.join((ROOT/n).read_text() for n in a.SOURCES)
 marker='end AIpp.CRE'
 c.require(code.count(marker)==1,'namespace marker')
 code=code.replace(marker,'\n'.join('#print axioms '+n for n in p.PRIVATE)+'\n'+marker,1)
 marker='end AIpp.URC'
 c.require(code.count(marker)==1,'URC namespace marker')
 code=code.replace(marker,'\n'.join('#print axioms '+n for n in PRIVATE)+'\n'+marker,1)
 with tempfile.TemporaryDirectory() as t:
  path=Path(t)/'URCExtended.lean'; path.write_text(code)
  q=subprocess.run(['lean',str(path)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end=''); c.require(q.returncode==0 and not q.stderr,'Lean extended failure '+q.stderr); audit(q.stdout)
 Path(out).write_text(json.dumps(dict(private=p.PRIVATE+PRIVATE,theorems=a.NAMES,axiom_records=122,source_sha256=hashes,production_approval='BLOCKED'),indent=2)+'\n')
 print('URC extended audit PASS')
if __name__=='__main__': run(sys.argv[1])
