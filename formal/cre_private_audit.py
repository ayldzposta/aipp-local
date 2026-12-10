import json,re,subprocess,tempfile,sys
from pathlib import Path
import cre_audit as a
import csg_audit as c
ROOT=a.ROOT
PRIVATE=['digitNext','carryTen','boundedInduction']
def audit(s):
 lines=s.splitlines(); historical=[f"'{n}' does not depend on any axioms" for n in a.cru.expected()]; public=[f"'AIpp.CRE.{n}' does not depend on any axioms" for n in a.NAMES]
 c.require(len(lines)==91 and lines[:76]==historical and lines[79:]==public,'private audit inventory')
 for line,n in zip(lines[76:79],PRIVATE):
  c.require(re.fullmatch(r"'_private\.[^']+\.AIpp\.CRE\."+n+r"' does not depend on any axioms",line) is not None,'private axiom '+n)
def run(out):
 a.baseline(); v=subprocess.check_output(['lean','--version'],text=True); c.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 review=json.loads((ROOT/'conformance/CRE_PHASE_A_29725114.json').read_text()); c.require(review['source_sha256']=={n:c.sha((ROOT/n).read_bytes()) for n in a.SOURCES},'Phase A source binding')
 code='\n'.join((ROOT/n).read_text() for n in a.SOURCES); marker='end AIpp.CRE'; c.require(code.count(marker)==1,'namespace marker'); code=code.replace(marker,'\n'.join('#print axioms '+n for n in PRIVATE)+'\n'+marker,1)
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'CREPrivate.lean'; p.write_text(code); q=subprocess.run(['lean',str(p)],capture_output=True,text=True,timeout=600)
 print(q.stdout,end=''); c.require(q.returncode==0 and not q.stderr,'Lean private failure '+q.stderr); audit(q.stdout)
 Path(out).write_text(json.dumps({'private':PRIVATE,'axiom_records':91,'source_sha256':review['source_sha256'],'production_approval':'BLOCKED'},indent=2)+'\n'); print('CRE private audit PASS')
if __name__=='__main__': run(sys.argv[1])
