import hashlib,json,sys,subprocess,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
PIN='04c4bd73da5d6b6f087a2ecd94c67225e8508f5c0ab76ac102556536622203a4'
def sha(b):return hashlib.sha256(b).hexdigest()
def require(ok,msg):
 if not ok:raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972596-Complete.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()];sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums) and sums=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'coverage')
 hashes=json.loads(f['gate/report.json'])['source_sha256'];require(len(hashes)==685,'inventory')
 for n,h in hashes.items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'drift '+n)
 return f
PLAN=[(0,0),(0,0),(0,1),(1,4),(2,1),(0,0),(1,0),(1,0),(3,0)]
def replay(raw):
 require(len(raw)<4096,'bound');rows=[tuple(map(int,l.split())) for l in raw.decode('ascii').splitlines()];require(len(rows)==len(PLAN),'length')
 require(raw==''.join(' '.join(map(str,r))+'\n' for r in rows).encode(),'canonical')
 live=set();edges=[];states=[[]]
 for row,(op,arg) in zip(rows,PLAN):
  require(len(row)==5 and row[:2]==(op,arg),'operation');result=0
  if op==0:
   e=[] if arg==0 else [arg-1];require(set(e)<=live,'edge');live.add(len(edges));edges.append(e)
  elif op==1:
   work=[i for i in range(len(edges)) if arg&(1<<i)];seen=set()
   while work:
    i=work.pop();require(i in live,'root');
    if i not in seen:seen.add(i);work.extend(edges[i])
   result=len(live-seen);live=seen
  else:require(arg<len(edges) and arg not in live,'stale');result=1
  require(row[2:]==(len(edges),sum(1<<i for i in live),result),'observation');states.append([i in live for i in range(len(edges))])
 return states

def run(witness,out):
 baseline();raw=Path(witness).read_bytes();states=replay(raw)
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 p=subprocess.run(['lean',str(ROOT/'formal/mlr/MLR.lean')],capture_output=True,text=True);print(p.stdout,end='');require(p.returncode==0 and not p.stderr,'Lean failure '+p.stderr)
 names=['retirementLength','stepMonotone','runMonotone'];require(set(p.stdout.splitlines())=={f"'AIpp.MLR.{n}' does not depend on any axioms" for n in names},'axioms')
 Path(out).write_text(json.dumps({'rows':len(states)-1,'states':states,'witness_sha256':sha(raw),'theorems':names,'scope':'direct Heap fixture; no mechanized witness linkage'},indent=2)+'\n');print('MLR lifetime replay PASS')
if __name__=='__main__':run(*sys.argv[1:])
