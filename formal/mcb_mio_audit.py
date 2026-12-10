import hashlib,json,subprocess,sys,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parent.parent
NAMES=('sound','complete','lengthSound')
def run(witness,out):
 raw=Path(witness).read_bytes()
 if len(raw)>16384 or not raw.endswith(b'\n'): raise ValueError('witness bound')
 rows=[[int(x) for x in line.split(' ')] for line in raw.decode('ascii').splitlines()]
 if len(rows)!=18 or any(len(r)>128 or any(x<0 or x>4096 for x in r) for r in rows): raise ValueError('row bound')
 if raw!=(''.join(' '.join(map(str,r))+'\n' for r in rows)).encode(): raise ValueError('noncanonical encoding')
 v=subprocess.check_output(['lean','--version'],text=True)
 if 'version 4.19.0' not in v or '6caaee842e94' not in v: raise ValueError('Lean pin')
 def literal(rs): return '['+','.join('['+','.join(map(str,r))+']' for r in rs)+']'
 code=(ROOT/'formal/mcb_mio/MCBMIO.lean').read_text()
 code+='\nexample : AIpp.MCBMIO.check '+literal(rows)+' = true := by decide\n'
 # Each mutation is a separate kernel-checked rejection of a normalized fixture.
 for i in range(12):
  bad=[r[:] for r in rows];bad[i][-1]+=1
  code+='example : AIpp.MCBMIO.check '+literal(bad)+' = false := by decide\n'
 with tempfile.TemporaryDirectory() as t:
  p=Path(t)/'M.lean';p.write_text(code)
  q=subprocess.run(['lean',str(p)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=300)
 print(q.stdout,end='')
 expected=[f"'AIpp.MCBMIO.{n}' does not depend on any axioms" for n in NAMES]
 if q.returncode or q.stdout.splitlines()!=expected: raise ValueError('exact MCB-MIO axiom audit')
 paths=['src/mir.rs','src/heap.rs','tests/mio2972579.rs','tests/mcb_mio2972590.rs','formal/mcb_mio/MCBMIO.lean','formal/mcb_mio_audit.py']
 Path(out).write_text(json.dumps(dict(rows=18,mutations=12,witness_sha256=hashlib.sha256(raw).hexdigest(),sources={n:hashlib.sha256((ROOT/n).read_bytes()).hexdigest() for n in paths},universal_correspondence='OPEN',production_approval='BLOCKED'),sort_keys=True,indent=2)+'\n')
 print('MCB-MIO fixture equality and 12 row mutations PASS')
if __name__=='__main__':run(*sys.argv[1:])
