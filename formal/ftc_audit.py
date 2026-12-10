"""Run Lean on every canonical TSV row; separate historical theorem inventory."""
import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent
NAMES=('src/mir.rs','tests/mcb2972587.rs','formal/RTR.lean','formal/ftc/FTC.lean','formal/ftc_audit.py')
def require(ok,msg):
    if not ok: raise ValueError(msg)
def run(witness,out):
    raw=Path(witness).read_bytes(); require(len(raw)<=5000000,'size limit')
    v=subprocess.check_output(['lean','--version'],cwd=ROOT,text=True)
    require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
    code=(ROOT/'RTR.lean').read_text()+'\n'+(ROOT/'ftc/FTC.lean').read_text()
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'FTC.lean'; p.write_text(code)
        w=Path(t)/'witness.tsv'; w.write_bytes(raw)
        result=subprocess.run(['lean','--run',str(p),str(w)],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
    print(result.stdout,end='')
    require(result.returncode==0 and result.stdout.splitlines().count('FTC Lean full trace PASS; 300003 rows')==1,'Lean checker failed')
    require('sorryAx' not in result.stdout and 'warning:' not in result.stdout and 'error:' not in result.stdout,'formal diagnostics')
    for n in ('rowSound','tickSound','rejectSound'):
        require(sum(l.startswith("'AIpp.FTC."+n+"'") for l in result.stdout.splitlines())==1,'axiom audit '+n)
    Path(out).write_text(json.dumps({'rows':300003,'witness_sha256':hashlib.sha256(raw).hexdigest(),'sources':{n:hashlib.sha256((ROOT.parent/n).read_bytes()).hexdigest() for n in NAMES},'lean_output':result.stdout.splitlines(),'universal_correspondence':'OPEN','production_approval':'BLOCKED'},sort_keys=True,indent=2)+'\n')
if __name__=='__main__': run(*sys.argv[1:])
