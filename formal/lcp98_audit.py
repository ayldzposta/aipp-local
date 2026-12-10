import json,sys,subprocess,zipfile
from pathlib import Path
import mlr_audit as m
ROOT=m.ROOT
PIN="4a229d35882c1fc25780d2206b867a9cf5d33987f7dff0c1b43ff4eb06d13e5c"
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972597.zip';m.require(m.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  m.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 m.require(len(pairs)==len(sums) and sums=={n:m.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 hashes=json.loads(f['gate/report.json'])['source_sha256'];m.require(len(hashes)==692,'inventory')
 for n,h in hashes.items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:m.require(m.sha((ROOT/n).read_bytes())==h,'drift '+n)
 return f

def state(xs):return '['+', '.join('AIpp.MLR.Life.live' if x else 'AIpp.MLR.Life.retired' for x in xs)+']'
def chain(raw):
 states=m.replay(raw); steps=[]
 for i,(a,b) in enumerate(zip(states,states[1:])):
  op=m.PLAN[i][0]; cur=a[:]
  if op==0:
   m.require(b==a+[True],'allocation');steps.append((a,b,'AIpp.MLR.Step.alloc'))
  elif op==1:
   m.require(len(a)==len(b),'length')
   for j,(x,y) in enumerate(zip(a,b)):
    if x!=y:
     m.require(x and not y,'resurrection'); nxt=cur[:];nxt[j]=False
     proof='AIpp.MLR.Retire.here'
     for _ in range(j):proof='(AIpp.MLR.Retire.there '+proof+')'
     steps.append((cur,nxt,'AIpp.MLR.Step.retire ('+proof+')'));cur=nxt
   m.require(cur==b,'collection')
   if a==b:steps.append((a,b,'AIpp.MLR.Step.reject'))
  else:
   m.require(a==b,'reject');steps.append((a,b,'AIpp.MLR.Step.reject'))
 return states,steps

def generate(raw):
 states,steps=chain(raw); lines=[]
 for i,(a,b,p) in enumerate(steps):lines.append(f'theorem lcp98Step{i} : AIpp.MLR.Step {state(a)} {state(b)} := {p}')
 proof='AIpp.MLR.Run.nil'
 for i in reversed(range(len(steps))):proof=f'AIpp.MLR.Run.cons lcp98Step{i} ({proof})'
 lines.append(f'theorem lcp98Witness : AIpp.MLR.Run {state(states[0])} {state(states[-1])} := {proof}')
 lines.append('#print axioms lcp98Witness')
 return '\n'.join(lines)+'\n',len(steps)
def run(witness,out):
 f=baseline();raw=Path(witness).read_bytes();m.require(raw==f['mlr-witness.tsv'],'historical fixture drift'); generated,n=generate(raw)
 v=subprocess.check_output(['lean','--version'],text=True);m.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 source=(ROOT/'formal/mlr/MLR.lean').read_text()+'\n'+(ROOT/'formal/lcp98/LCP.lean').read_text()+'\n'+generated
 p=subprocess.run(['lean','--stdin'],input=source,text=True,capture_output=True,timeout=120);print(p.stdout,end='');m.require(p.returncode==0 and not p.stderr,'Lean failure '+p.stderr)
 names=['AIpp.MLR.retirementLength','AIpp.MLR.stepMonotone','AIpp.MLR.runMonotone','AIpp.LCP98.prepend','AIpp.LCP98.two','lcp98Witness'];m.require(sorted(p.stdout.splitlines())==sorted(f"'{x}' does not depend on any axioms" for x in names),'exact axioms')
 Path(out).with_suffix('.lean').write_text(generated)
 Path(out).write_text(json.dumps({'witness_sha256':m.sha(raw),'generated_sha256':m.sha(generated.encode()),'primitive_steps':n,'scope':'fixed fixture, Python decoding trusted, no universal correspondence'},indent=2)+'\n');print('LCP connected Run PASS')
if __name__=='__main__':run(*sys.argv[1:])
