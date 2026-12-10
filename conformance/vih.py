"""Scoped verification workspace utilities; Linux, Python 3."""
import hashlib,json,os,shutil,stat,sys,time,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
PIN='cf74e210d3dafffe61c04d9678ccbf3f3f2ad9ad10d3954c8c74234b606b8ed5'
def baseline():
 p=ROOT/'audit-history/aiplus-evidence-29725105.zip'
 if hashlib.sha256(p.read_bytes()).hexdigest()!=PIN: raise ValueError('baseline pin')
 with zipfile.ZipFile(p) as z:
  names=z.namelist(); prefix='aiplus-evidence-29725105/'
  if z.testzip() or len(names)!=len(set(names)) or any(not n.startswith(prefix) or '..' in Path(n).parts for n in names): raise ValueError('archive')
  f={n[len(prefix):]:z.read(n) for n in names if not n.endswith('/')}
  pairs=[s.split('  ',1) for s in f['SHA256SUMS'].decode().splitlines()]
  if len(pairs)!=236 or {n.removeprefix('./'):h for h,n in pairs}!={n:hashlib.sha256(b).hexdigest() for n,b in f.items() if n!='SHA256SUMS'}: raise ValueError('manifest')
  r=json.loads(f['gate/report.json']); a=json.loads(f['REQUIREMENT_STATUS.json'])
  from collections import Counter
  import ecr10_assessment
  if len(r['source_sha256'])!=735 or r['gate']!='APPROVAL BLOCKED' or Counter(x['status'] for x in r['results'])!={'PASS':298} or ecr10_assessment.binding(r,a)!=a['binding']: raise ValueError('gate')
  for n,h in r['source_sha256'].items():
   if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'} and hashlib.sha256((ROOT/n).read_bytes()).hexdigest()!=h: raise ValueError('source '+n)
 print('VIH baseline integrity PASS; 236 hashes; production BLOCKED')
def preflight(path,gib):
 p=Path(path); v=os.statvfs(p); free=v.f_bavail*v.f_frsize
 if gib<1 or free<gib*1024**3 or v.f_favail<10000: raise ValueError(f'insufficient disk/inodes: {p}: {free} bytes, {v.f_favail} inodes')
 return free
def cleanup(root,child=None):
 p=Path(root)
 if p.is_symlink() or not p.is_dir() or not p.name.startswith('aiplus-vih-') or p.stat().st_uid!=os.getuid() or stat.S_IMODE(p.stat().st_mode)!=0o700: raise ValueError('unsafe workspace')
 if child is not None and child not in {'default','arena','reserve','all_dead','combined'}: raise ValueError('unsafe child')
 q=p if child is None else p/child
 if q.is_symlink(): raise ValueError('symlink target')
 if q.exists(): shutil.rmtree(q)
def monitor(root,out):
 p=Path(root); peak=0; initial=shutil.disk_usage(p).free
 with open(out,'x',buffering=1) as f:
  f.write('epoch_seconds,free_bytes,sampled_peak_consumed_bytes\n')
  while p.is_dir():
   free=shutil.disk_usage(p).free; peak=max(peak,initial-free)
   f.write(f'{time.time():.3f},{free},{peak}\n');time.sleep(1)
if __name__=='__main__':
 cmd,*args=sys.argv[1:]
 if cmd=='baseline': baseline()
 elif cmd=='preflight': print('VIH free bytes:',preflight(args[0],int(args[1])))
 elif cmd=='cleanup': cleanup(*args)
 elif cmd=='monitor': monitor(*args)
 else: raise SystemExit('unknown command')
