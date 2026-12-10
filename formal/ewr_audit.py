"""Connected per-frame lifecycle runs, not a global panic-mode refinement."""
import hashlib,json,subprocess,sys,zipfile,tempfile
from pathlib import Path
import mcb_ecfr_audit as old
ROOT=Path(__file__).resolve().parent.parent
PIN='59a00015cb45bb3d234c9299205a9485bcfb6c34b14c8503cd9871af9a4088d0'
NAMES=('initialInvariant','stepPreserve','runPreserve','terminalAccounting','dispatchLifo','registrationFresh')
def require(b,msg):
 if not b: raise ValueError(msg)
def sha(b):return hashlib.sha256(b).hexdigest()
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972594.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()];sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums) and sums=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage')
 r=json.loads(f['gate/report.json']);require(len(r['source_sha256'])==671,'inventory')
 for n,h in r['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f

def decode(raw):
 require(len(raw)<=16384,'byte bound'); rows=[list(map(int,l.split())) for l in raw.decode('ascii').splitlines()];require(all(len(r)==4 for r in rows),'shape');require(raw==''.join(' '.join(map(str,r))+'\n' for r in rows).encode(),'canonical');return rows

def generate(rows):
 old.validate(rows)
 states={}; proofs={}; events={}
 for c,f,i,k in rows:
  key=(c,f);a,r,v,n=states.setdefault(key,([],[],[],0));before=(a[:],r[:],v[:],n)
  if k==0:a.insert(0,i);v.insert(0,i);ctor='register (by decide)';event='register'
  elif k==1:a.pop(0);r.insert(0,i);ctor=event='dispatch'
  elif k in (2,3):r.pop(0);n+=1;ctor=event='complete' if k==2 else 'interrupt'
  else:
   if a and a[0]==i:a.pop(0);ctor='cancelActive'
   else:r.pop(0);ctor='cancelRunning'
   n+=1;event='cancel'
  states[key]=(a,r,v,n)
  ev=f'AIpp.EWR.Event.{event} {i}';events.setdefault(key,[]).append(ev);proofs.setdefault(key,[]).append('AIpp.EWR.Step.'+ctor)
 code=[]
 for key,(a,r,v,n) in sorted(states.items()):
  require(not a and not r and n==len(v),'terminal accounting');end=f'⟨{a},{r},{v},{n}⟩';es='['+', '.join(events[key])+']';proof='AIpp.EWR.Run.nil'
  for p in reversed(proofs[key]):proof=f'AIpp.EWR.Run.cons ({p}) ({proof})'
  code.append(f'example : AIpp.EWR.Run AIpp.EWR.initial {es} {end} := {proof}')
 return code

def run(witness,out):
 f=baseline();raw=Path(witness).read_bytes();require(raw==f['mcb-ecfr-witness.tsv'],'accepted fixture continuity');rows=decode(raw);code=generate(rows)
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'EWR.lean';p.write_text((ROOT/'formal/ewr/EWR.lean').read_text()+'\n'+'\n'.join(code)+'\n');q=subprocess.run(['lean',str(p)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
 print(q.stdout,end='');require(q.returncode==0,'Lean failure');lines=q.stdout.splitlines();require(len(lines)==len(NAMES) and all(line.startswith(f"'AIpp.EWR.{n}' ") and 'sorryAx' not in line for n,line in zip(NAMES,lines)),'axiom inventory')
 Path(out).write_text(json.dumps(dict(rows=len(rows),connected_frame_runs=len(code),witness_sha256=sha(raw),axiom_log=lines,global_mode='OPEN',universal_correspondence='OPEN',production_approval='BLOCKED'),sort_keys=True,indent=2)+'\n');print('EWR connected frame replay PASS')
if __name__=='__main__':run(*sys.argv[1:])
