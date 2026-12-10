"""Separate pure checker proof and bounded chunk replay; historical sources untouched."""
import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent
NAMES=('sound','complete','canonicalLength','lengthSound','runSound')
def require(ok,msg):
    if not ok: raise ValueError(msg)
def run(witness,out):
    raw=Path(witness).read_bytes(); require(len(raw)<=5000000,'size limit')
    require(raw.endswith(b'\n'),'final newline')
    lines=raw.decode('ascii').splitlines(keepends=True)
    require(len(lines)==300003,'row count')
    v=subprocess.check_output(['lean','--version'],text=True,cwd=ROOT)
    require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
    ftc=(ROOT/'ftc/FTC.lean').read_text().split('\ndef main ',1)[0]
    code=(ROOT/'RTR.lean').read_text()+'\n'+ftc+'\n'+(ROOT/'fts/FTS.lean').read_text()
    # Bounded chunks avoid a 100001-deep recursive executable call.
    code+='\ndef main (args : List String) : IO Unit := do\n  match args with\n  | [path] =>\n    let f ← IO.FS.Handle.mk path IO.FS.Mode.read\n    for n in [0, 2, 10] do\n      for chunk in [:391] do\n        let start := chunk * 256\n        let k := min 256 (100001-start)\n        let mut rows : List String := []\n        for _ in [:k] do\n          rows := (← f.getLine) :: rows\n        unless AIpp.FTS.check k n start rows.reverse do\n          throw (IO.userError "FTS mismatch")\n    unless (← f.getLine).isEmpty do\n      throw (IO.userError "FTS trailing data")\n    IO.println "FTS full chunk replay PASS; 300003 rows"\n  | _ => throw (IO.userError "expected witness path")\n'
    with tempfile.TemporaryDirectory() as t:
        p=Path(t)/'FTS.lean'; p.write_text(code); w=Path(t)/'w.tsv'; w.write_bytes(raw)
        q=subprocess.run(['lean','--run',str(p),str(w)],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
    print(q.stdout,end='')
    expected=[f"'AIpp.FTS.{n}' does not depend on any axioms" for n in NAMES]+['FTS full chunk replay PASS; 300003 rows']
    require(q.returncode==0 and q.stdout.splitlines()==expected,'exact FTS axiom/output audit')
    paths=['formal/RTR.lean','formal/ftc/FTC.lean','formal/fts/FTS.lean','formal/fts_audit.py','src/mir.rs','tests/mcb2972587.rs']
    Path(out).write_text(json.dumps({'rows':len(lines),'witness_sha256':hashlib.sha256(raw).hexdigest(),'sources':{n:hashlib.sha256((ROOT.parent/n).read_bytes()).hexdigest() for n in paths},'lean_output':expected,'whole_io_soundness':'OPEN','universal_correspondence':'OPEN','production_approval':'BLOCKED'},sort_keys=True,indent=2)+'\n')
if __name__=='__main__': run(*sys.argv[1:])
