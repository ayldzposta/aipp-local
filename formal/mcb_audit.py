"""Validate every exported row; kernel-check selected steps and compressed runs."""
import hashlib,json,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
FUEL=100000
def require(ok,msg):
    if not ok: raise ValueError(msg)
def validate(raw):
    rows=raw.splitlines(); require(len(rows)==3*(FUEL+1),'row count')
    samples=[]
    for j,n in enumerate((0,2,10)):
        for i in range(FUEL+1):
            row=rows[j*(FUEL+1)+i]
            require(row==f'{n}\t{i}\t{i%(n+1)}\t{int(i==FUEL)}'.encode(),'row mismatch')
            if i in (0,1,FUEL-1,FUEL): samples.append((n,i))
    return samples
def proof(samples):
    lines=[]
    for n,i in samples:
        b=FUEL-i
        if b: lines.append(f'example : AIpp.RTR.Step (.running {b} {i}) (.running {b-1} {i+1}) := AIpp.RTR.Step.tick')
        else: lines.append(f'example : AIpp.RTR.Step (.running 0 {i}) (.failed {i}) := AIpp.RTR.Step.reject')
    lines.append('example : AIpp.RTR.Run (.running 100000 0) (.failed 100000) := AIpp.RTR.drain 100000 0')
    return '\n'.join(lines)+'\n'
def run(witness,out):
    raw=Path(witness).read_bytes(); samples=validate(raw)
    v=subprocess.run(['lean','--version'],cwd=ROOT,capture_output=True,text=True,check=True).stdout
    require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
    code=(ROOT/'RTR.lean').read_text()+'\n'+proof(samples)
    p=subprocess.run(['lean','--stdin'],input=code,text=True,cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
    require(p.returncode==0 and not p.stdout.strip(),'Lean failure '+p.stdout)
    result={'witness_sha256':hashlib.sha256(raw).hexdigest(),'rows':300003,'sampled_steps':len(samples),'compressed_run_examples':1,'universal_correspondence':'OPEN','production_approval':'BLOCKED','sources':{n:hashlib.sha256((ROOT.parent/n).read_bytes()).hexdigest() for n in ('src/mir.rs','tests/mcb2972587.rs','formal/RTR.lean','formal/mcb_audit.py')}}
    Path(out).write_text(json.dumps(result,sort_keys=True,indent=2)+'\n'); print('MCB scoped witness PASS; 300003 rows; 12 sampled steps; 1 compressed run')
if __name__=='__main__': run(*sys.argv[1:])
