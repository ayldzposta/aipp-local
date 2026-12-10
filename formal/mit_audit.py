import hashlib,json,subprocess,sys,tempfile,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
PIN='15fe0dec177c6122d2bc1fc6ee1bf6f817ff131cdeeae7ab8efb492248a76531'
NAMES=('initialInvariant','stepPreserve','runPreserve','allocationFresh')
def sha(b):return hashlib.sha256(b).hexdigest()
def require(b,msg):
 if not b:raise ValueError(msg)
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-2972595.zip';require(sha(p.read_bytes())==PIN,'baseline pin')
 with zipfile.ZipFile(p) as z:
  require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()];sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums) and sums=={n:sha(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage')
 hashes=json.loads(f['gate/report.json'])['source_sha256'];require(len(hashes)==678,'inventory')
 for n,h in hashes.items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(sha((ROOT/n).read_bytes())==h,'source drift '+n)
 return f
def generate(raw):
 require(len(raw)<=16384,'bound');rows=[list(map(int,l.split())) for l in raw.decode('ascii').splitlines()];require(len(rows)==18 and raw==''.join(' '.join(map(str,r))+'\n' for r in rows).encode(),'canonical')
 runs={};counts={}
 for row in rows:
  c,seq,block,ip,depth,*tail=row;require(c in (0,1,2) and all(0<=x<=4096 for x in row),'range')
  run=runs.setdefault(c,[]);n=counts.get(c,0);require(seq==len(run),'sequence')
  it=iter(tail);nf=next(it);ids=[next(it) for _ in range(nf)];require(nf==depth==next(it) and len(set(ids))==nf,'frames');bs=[]
  for f in ids:
   slots=set()
   for _ in range(next(it)):
    slot,obj=next(it),next(it);require(slot not in slots and obj<n,'binding');slots.add(slot);bs.append((f,slot,obj))
  a=next(it);require(a in (0,1),'allocation count')
  if a:
   require(next(it)==n,'fresh ordinal')
   for _ in range(next(it)):require(next(it)<n,'edge')
  ret=next(it);require(ret in (0,1),'return flag')
  if ret:
   fr,to,d=next(it),next(it),next(it);require(len(ids)>=2 and (fr,to)==(ids[-1],ids[-2]),'return frames');prior=next(it);require(prior in (0,1),'prior flag')
   if prior:require(next(it)<n,'prior')
   require(next(it)<n,'return identity range')
  require(next(it,None) is None,'trailing fields');counts[c]=n+a;run.append((a,bs))
 require([len(runs[c]) for c in range(3)]==[7,7,4],'fixture counts')
 code=[]
 for c,run in sorted(runs.items()):
  proof='AIpp.MIT.Run.nil'
  for a,bs in reversed(run):
   ctor='allocate' if a else 'observe';literal='['+','.join(f'({f},{s},{o})' for f,s,o in bs)+']'
   # Explicit target bindings fix intermediate states for elaboration.
   tactic='by intro b hb; simp at hb' if not bs else 'by intro b hb; simp only [List.mem_cons, List.not_mem_nil, or_false] at hb; rcases hb with '+ ' | '.join(['rfl']*len(bs))+' <;> decide'
   proof=f'AIpp.MIT.Run.cons (AIpp.MIT.Step.{ctor} (bs := {literal}) ({tactic})) ({proof})'
  code.append(f'example : AIpp.MIT.Run AIpp.MIT.initial ⟨{counts[c]}, []⟩ := {proof}')
 return code
def run(witness,out):
 f=baseline();raw=Path(witness).read_bytes();require(raw==f['mcb-mio-witness.tsv'],'fixture continuity');code=generate(raw)
 v=subprocess.check_output(['lean','--version'],text=True);require('version 4.19.0' in v and '6caaee842e94' in v,'Lean pin')
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'MIT.lean';p.write_text((ROOT/'formal/mit/MIT.lean').read_text()+'\n'+'\n'.join(code)+'\n');q=subprocess.run(['lean',str(p)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
 print(q.stdout,end='');require(q.returncode==0 and q.stdout.splitlines()==[f"'AIpp.MIT.{n}' does not depend on any axioms" for n in NAMES],'exact axiom audit')
 Path(out).write_text(json.dumps(dict(rows=18,connected_runs=len(code),witness_sha256=sha(raw),axiom_log=q.stdout.splitlines(),retirement='OPEN',copy_semantics='OPEN',universal_correspondence='OPEN',production_approval='BLOCKED'),sort_keys=True,indent=2)+'\n');print('MIT connected snapshot replay PASS')
if __name__=='__main__':run(*sys.argv[1:])
