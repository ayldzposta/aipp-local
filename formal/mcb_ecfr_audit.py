import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
NAMES=('dispatchLifo','dispatchPush','completePop','registerFresh')
def require(b,msg):
 if not b: raise ValueError(msg)
def validate(rows):
 require(0<len(rows)<=128,'row count')
 states={}; seen={}; dispatch={}; cases=[]; proof=[]
 for c,f,i,k in rows:
  require(0<=c<=3 and 0<=f<=64 and 0<=i<=64 and 0<=k<=4,'field bounds')
  if not cases or cases[-1]!=c: cases.append(c)
  a,r,v=states.setdefault((c,f),([],[],[])); before=(a[:],r[:],v[:]); key=(c,i)
  if k==0:
   require(key not in seen,'duplicate registration');seen[key]=f;a.insert(0,i);v.insert(0,i);ctor='register (by decide)';event='register'
  else:
   require(seen.get(key)==f,'unknown registration/frame')
   if k==1:
    require(a and a[0]==i,'non-LIFO dispatch');a.pop(0);r.insert(0,i);dispatch.setdefault(c,[]).append(i);ctor='dispatch';event='dispatch'
   elif k in (2,3):
    require(r and r[0]==i,'invalid completion/interruption');r.pop(0);ctor=event='complete' if k==2 else 'interrupt'
   else:
    if a and a[0]==i:a.pop(0);ctor='cancelActive'
    elif r and r[0]==i:r.pop(0);ctor='cancelRunning'
    else:raise ValueError('invalid cancellation')
    event='cancel'
  def state(s):return '⟨'+','.join(str(x) for x in s)+'⟩'
  proof.append(f'example : AIpp.MCBECFR.Step {state(before)} (.{event} {i}) {state((a,r,v))} := AIpp.MCBECFR.Step.{ctor}')
 require(cases==[0,1,2,3] and dispatch=={0:[1,0],1:[2,1,0],2:[2],3:[2,1,0]},'fixture dispatch')
 require(all(not a and not r for a,r,v in states.values()),'undrained ledger')
 require([sum(x[0]==c for x in rows) for c in range(4)]==[6,9,7,9],'fixture event count')
 return proof
def run(witness,out):
 raw=Path(witness).read_bytes();require(len(raw)<=16384,'byte bound');rows=[list(map(int,l.split())) for l in raw.decode('ascii').splitlines()];require(all(len(r)==4 for r in rows),'row shape');require(raw==''.join(' '.join(map(str,r))+'\n' for r in rows).encode(),'canonical encoding')
 proof=validate(rows)
 mutations=[rows[1:],rows+rows[-1:], [r[:] for r in rows], [r[:] for r in rows]]
 mutations[2][0][3]=1;mutations[3][0][1]=64
 for bad in mutations:
  try:validate(bad)
  except ValueError:continue
  raise ValueError('mutation accepted')
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'M.lean';p.write_text((ROOT/'formal/mcb_ecfr/MCBECFR.lean').read_text()+'\n'+'\n'.join(proof)+'\n');q=subprocess.run(['lean',str(p)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
 print(q.stdout,end='');require(q.returncode==0 and q.stdout.splitlines()==[f"'AIpp.MCBECFR.{n}' does not depend on any axioms" for n in NAMES],'exact axiom audit')
 paths=['src/mir.rs','src/cleanup_audit.rs','src/semantic_correspondence.rs','src/exceptional_machine.rs','tests/mcb_ecfr2972591.rs','formal/mcb_ecfr/MCBECFR.lean','formal/mcb_ecfr_audit.py'];H=lambda b:hashlib.sha256(b).hexdigest()
 Path(out).write_text(json.dumps(dict(rows=len(rows),mutations=4,witness_sha256=H(raw),sources={n:H((ROOT/n).read_bytes()) for n in paths},universal_correspondence='OPEN',production_approval='BLOCKED'),sort_keys=True,indent=2)+'\n');print('MCB-ECFR lifecycle replay PASS')
if __name__=='__main__':run(*sys.argv[1:])
