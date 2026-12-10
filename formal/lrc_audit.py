"""Fixed runtime projection; absence from reachable graph is inferred retirement."""
import json,sys,subprocess,zipfile
from pathlib import Path
import mlr_audit as m
from lcp98_audit import state
ROOT=m.ROOT
PIN='c12741393f3d0aec60190c629757b70a910ff85761cb986c4582f24f1dd88a43'
FIXTURE=b'A 0 -\nA 1 0\nA 2 -\nC 1 0 1\nC 1 0 1\nA 3 -\n'
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725103.zip';m.require(m.sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  ns=z.namelist();prefix='aiplus-evidence-29725103/'
  m.require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
  f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
 m.require(len(pairs)==len(sums)==229 and sums=={n:m.sha(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
 gate=json.loads(f['gate/report.json']);m.require(gate['gate']=='APPROVAL BLOCKED' and len(gate['source_sha256'])==726,'gate')
 for n,h in gate['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:m.require(m.sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f
def replay(raw):
 m.require(len(raw)<=1024 and raw==FIXTURE,'fixture projection')
 live=[];edges=[];steps=[]
 for line in raw.decode().splitlines():
  op,*v=line.split();a=live[:]
  if op=='A':
   n=int(v[0]);es=[] if v[1]=='-' else [int(v[1])];m.require(n==len(live) and all(live[i] for i in es),'allocation');edges.append(es);live.append(True);steps.append((a,live[:],'AIpp.MLR.Step.alloc'))
  else:
   root=int(v[0]);keep={root};work=[root]
   while work:
    i=work.pop();m.require(live[i],'dead root')
    for j in edges[i]:
     if j not in keep:keep.add(j);work.append(j)
   m.require(keep==set(map(int,v[1:])),'survivors')
   for i,x in enumerate(live):
    if x and i not in keep:
     a=live[:];live[i]=False;proof='AIpp.MLR.Retire.here'
     for _ in range(i):proof='(AIpp.MLR.Retire.there '+proof+')'
     steps.append((a,live[:],'AIpp.MLR.Step.retire ('+proof+')'))
 return steps
def generate(raw):
 steps=replay(raw);lines=[]
 for i,(a,b,p) in enumerate(steps):lines.append(f'theorem lrcStep{i} : AIpp.MLR.Step {state(a)} {state(b)} := {p}')
 proof='AIpp.MLR.Run.nil'
 for i in reversed(range(len(steps))):proof=f'AIpp.MLR.Run.cons lrcStep{i} ({proof})'
 lines.extend([f'theorem lrcWitness : AIpp.MLR.Run [] {state(steps[-1][1])} := {proof}', '#print axioms lrcWitness'])
 return '\n'.join(lines)+'\n'
def run(witness,out):
 baseline();raw=Path(witness).read_bytes();g=generate(raw)
 v=subprocess.check_output(['lean','--version'],text=True);m.require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 p=subprocess.run(['lean','--stdin'],input=(ROOT/'formal/mlr/MLR.lean').read_text()+'\n'+g,text=True,capture_output=True,timeout=120);print(p.stdout,end='');m.require(p.returncode==0 and not p.stderr,'Lean failure '+p.stderr)
 names=['AIpp.MLR.retirementLength','AIpp.MLR.stepMonotone','AIpp.MLR.runMonotone','lrcWitness'];m.require(sorted(p.stdout.splitlines())==sorted(f"'{n}' does not depend on any axioms" for n in names),'exact axioms')
 Path(out).with_suffix('.lean').write_text(g);Path(out).write_text(json.dumps(dict(witness_sha256=m.sha(raw),generated_sha256=m.sha(g.encode()),primitive_steps=len(replay(raw)),collection_records=2,unchanged_collections=1,scope='fixed runtime projection; inferred retirement; universal linkage OPEN'),indent=2)+'\n');print('LRC connected runtime projection PASS')
if __name__=='__main__':run(*sys.argv[1:])
