"""Paired A/A and A/B measurements; no sample deletion."""
import importlib.util
import sys, argparse,os,pathlib,subprocess,tempfile,time,json,statistics,math,hashlib,random,select
workloads={
'scalar':('fn main(){var i=0;while i<4000{i+=1};print(i)}','4000\n'),
'allocation':('fn main(){var i=0;while i<4000{let x=[i];i+=1};print(i)}','4000\n'),
'cleanup':('fn main(){let keep=[42];defer{print(keep[0])};var i=0;while i<1000{let x=[i];i+=1}}','42\n'),
'nested':('fn main(){let keep=[[42]];var i=0;while i<1000{let x=[[i]];i+=1};print(keep[0][0])}','42\n'),
'calls':('fn f(x:Int)->Int{return x+1};fn main(){var i=0;while i<1000{i=f(i)};print(i)}','1000\n'),
'strings':('fn main(){var i=0;while i<1000{let x=trim(" a ");i+=1};print(i)}','1000\n'),
'long_lived':('fn main(){let keep=[42];var i=0;while i<4000{let x=[i];i+=1};print(keep[0])}','42\n'),
'mixed':('fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}','1000\n')}
def stats(x):
 x=sorted(x); n=len(x); return [(x[(n-1)//2]+x[n//2])/2,x[math.ceil(.95*n)-1],x[math.ceil(.99*n)-1]]
def compare(a,b,seed,limit,aa=False,reps=5000,alpha=.05):
 rng=random.Random(seed); n=len(a); observed=[100*(y/x-1) for x,y in zip(stats(a),stats(b))]; block=max(1,round(n**(1/3)))
 try: import numpy as np
 except ImportError: np=None
 boot=[]
 if np is not None:
  gen=np.random.default_rng(seed); av=np.asarray(a);bv=np.asarray(b); k=[(n-1)//2,n//2,math.ceil(.95*n)-1,math.ceil(.99*n)-1]
  for start in range(0,reps,128):
   ids=(gen.integers(0,n,size=(min(128,reps-start),math.ceil(n/block),1))+np.arange(block))%n;ids=ids.reshape(len(ids),-1)[:,:n]
   def q(v):
    x=np.partition(v[ids],k,axis=1);return np.stack(((x[:,k[0]]+x[:,k[1]])/2,x[:,k[2]],x[:,k[3]]),axis=1)
   boot.extend((100*(q(bv)/q(av)-1)).tolist())
 else:
  for _ in range(reps):
   ids=[]
   while len(ids)<n:
    start=rng.randrange(n);ids.extend((start+j)%n for j in range(block))
   ids=ids[:n];boot.append([100*(y/x-1) for x,y in zip(stats([a[i] for i in ids]),stats([b[i] for i in ids]))])
 ci=[[sorted(x[k] for x in boot)[int(alpha/2*reps)],sorted(x[k] for x in boot)[math.ceil((1-alpha/2)*reps)-1]] for k in range(3)]
 noise=all(abs(x)<=3 for x in observed) and all(lo>=-3 and hi<=3 for lo,hi in ci)
 status=decision(ci,aa,limit)
 return dict(delta_pct=observed,ci95=ci,interval_alpha=alpha,block_size=block,status=status,passed=status=='PASS',noise_ok=(status=='PASS' if aa else noise),bootstrap_engine='numpy' if np is not None else 'python')
def decision(ci,aa,limit=5):
 if aa:
  if any(lo>3 or hi< -3 for lo,hi in ci):return 'FAIL'
  return 'PASS' if all(lo>=-3 and hi<=3 for lo,hi in ci) else 'INCONCLUSIVE'
 if any(lo>limit for lo,hi in ci):return 'FAIL'
 return 'PASS' if all(hi<=limit for lo,hi in ci) else 'INCONCLUSIVE'
def context(pid):
 try:return {k:int(v.strip()) for k,v in (line.split(':',1) for line in pathlib.Path(f'/proc/{pid}/status').read_text().splitlines() if line.startswith(('voluntary_ctxt_switches:', 'nonvoluntary_ctxt_switches:')))}
 except OSError:return {}
def profile_identity(cpu):
 base=pathlib.Path('/sys/devices/system/cpu'); paths=[base/'online',base/'intel_pstate/no_turbo',base/f'cpu{cpu}/topology/thread_siblings_list']+list((base/f'cpu{cpu}/cpufreq').glob('scaling_*'))
 return {str(p):p.read_text().strip() for p in paths if p.name in ('online','no_turbo','thread_siblings_list','scaling_driver','scaling_governor','scaling_min_freq','scaling_max_freq')}
def guard(cpu):
 zones=[z for z in pathlib.Path('/sys/class/thermal').glob('thermal_zone*') if (z/'type').read_text().strip()=='x86_pkg_temp']
 if not zones:raise RuntimeError('CPU package sensor missing')
 if any(int((z/'temp').read_text())>75000 for z in zones):raise RuntimeError('benchmark temperature exceeds 75 C')
 return {str(p):p.read_text().strip() for p in pathlib.Path('/sys/devices/system/cpu').glob('cpu*/thermal_throttle/*_count')}
def telemetry(cpu):
 paths=[pathlib.Path(f'/sys/devices/system/cpu/cpu{cpu}/cpufreq/{x}') for x in ('scaling_cur_freq','scaling_governor')]+list(pathlib.Path('/sys/class/thermal').glob('thermal_zone*/temp')); d={}
 for p in paths:
  try:d[str(p)]=p.read_text().strip()
  except OSError:d[str(p)]=None
 return d
def main():
 p=argparse.ArgumentParser();p.add_argument('baseline');p.add_argument('candidate');p.add_argument('baseline_runner');p.add_argument('candidate_runner');p.add_argument('--cpu',type=int);p.add_argument('--samples',type=int,default=1000);p.add_argument('--sessions',type=int,default=3);p.add_argument('--aa',action='store_true');p.add_argument('--quick',action='store_true');p.add_argument('--checkpoint');a=p.parse_args();assert a.samples>=100 and a.samples%2==0 and a.sessions>=1
 cpu=a.cpu if a.cpu is not None else max(os.sched_getaffinity(0));os.sched_setaffinity(0,{cpu});bins=[str(pathlib.Path(x).resolve()) for x in (a.baseline,a.candidate,a.baseline_runner,a.candidate_runner)];rng=random.Random(2712);rows=[]
 hashes=[hashlib.sha256(pathlib.Path(b).read_bytes()).hexdigest() for b in bins]
 if a.aa and (hashes[0]!=hashes[1] or hashes[2]!=hashes[3]):raise ValueError('A/A binary mismatch')
 identity=dict(hashes=hashes,cpu=cpu,samples=a.samples,sessions=a.sessions,aa=a.aa,quick=a.quick,script=hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),host=profile_identity(cpu),kernel=os.uname().release,workloads=workloads,boot_id=pathlib.Path('/proc/sys/kernel/random/boot_id').read_text().strip(),numpy_version=__import__('numpy').__version__ if __import__('importlib').util.find_spec('numpy') else None)
 initial_throttle=guard(cpu)
 if not initial_throttle:raise RuntimeError('thermal counters missing')
 cp=pathlib.Path(a.checkpoint) if a.checkpoint else None
 if cp and cp.exists():
  old=json.loads(cp.read_text());assert old['identity']==json.loads(json.dumps(identity)),'checkpoint mismatch';rows=old['rows']; assert len({(r['session'],r['workload']) for r in rows})==len(rows),'duplicate checkpoint rows'
 nameset=['scalar','allocation','mixed'] if a.quick else list(workloads);total=a.sessions*len(nameset);started=time.monotonic();initial=len(rows)
 def save():
  if cp:
   tmp=cp.with_suffix('.tmp');tmp.write_text(json.dumps(dict(identity=identity,rows=rows)));tmp.replace(cp)

 with tempfile.TemporaryDirectory() as d:
  f=pathlib.Path(d)/'bench.aipp';e=pathlib.Path(d)/'expected.txt'
  for session in range(a.sessions):
   names=list(nameset);random.Random(2714+session).shuffle(names)
   for name in names:
    if any(r["session"]==session and r["workload"]==name for r in rows):continue
    rng=random.Random(f"2714:{session}:{name}");src,out=workloads[name];f.write_text(src);e.write_text(out);data={};tele=[]
    for mode in ('cli','runtime','batch'):
     procs=[]; samples=[[],[]];orders=[]
     try:
      if mode!='cli':
       for b in bins[2:]:procs.append(subprocess.Popen([b,str(f),str(e)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,bufsize=0))
      stages=[a.samples] if a.quick or not a.aa else sorted(set([a.samples, max(a.samples,2000),max(a.samples,5000)]));schedule=[];prev=0
      for end in stages:
       chunk=[[0,1]]*((end-prev)//2)+[[1,0]]*((end-prev)//2);rng.shuffle(chunk);schedule.extend(chunk);prev=end
      looks=[]
      warm=[[0,1]]*25+[[1,0]]*25;rng.shuffle(warm)
      for i,order in enumerate(warm+schedule):
       if i>=50:orders.append(order)
       if i%10==0:
        if guard(cpu)!=initial_throttle:raise RuntimeError("thermal throttling counter changed")
        tele.append(dict(mode=mode,pair=i,values=telemetry(cpu),context_switches={str(pid):context(pid) for pid in [os.getpid(),*[p.pid for p in procs]]}))
        if i%50==0:print(f'{name} {mode}: {i}/{50+stages[-1]} pairs; workloads {len(rows)}/{total}',file=sys.stderr,flush=True)
       for j in order:
        if mode=='cli':
         t=time.perf_counter_ns();r=subprocess.run([bins[j],'run-mir',str(f)],capture_output=True,check=True,timeout=30);ns=time.perf_counter_ns()-t
         if r.stdout!=out.encode() or r.stderr:raise RuntimeError('unexpected CLI output')
        else:
         proc=procs[j];proc.stdin.write(b'16\n' if mode=='batch' else b'run\n');proc.stdin.flush()
         if not select.select([proc.stdout],[],[],30)[0]:raise TimeoutError('runner')
         ns=int(proc.stdout.readline());assert ns>0
        if i>=50:samples[j].append(ns)
       if i>=50 and len(samples[0]) in stages:
        # Bonferroni across planned looks and three metrics; approximate block-bootstrap intervals.
        result=compare(*samples,rng.randrange(2**32),5,a.aa,500 if a.quick else 5000,alpha=.05/(3*len(stages)))
        looks.append(dict(n=len(samples[0]),**result))
        if result['status']!='INCONCLUSIVE':break
     finally:
      for proc in procs:
       proc.kill();proc.wait();proc.stdin.close();proc.stdout.close()
     data[mode]=dict(samples=samples,orders=orders,looks=looks,order_bias_pct={str(j):statistics.median([100*(b/a-1) for a,b,o in zip(*samples,orders) if o[0]==j]) for j in (0,1)},**result)
    rows.append(dict(session=session,workload=name,telemetry=tele,**data));save()
    eta=(time.monotonic()-started)/max(1,len(rows)-initial)*(total-len(rows));print(f'{len(rows)}/{total} ({100*len(rows)/total:.1f}%) ETA {eta/60:.1f} min',file=sys.stderr,flush=True)
 if guard(cpu)!=initial_throttle:raise RuntimeError("thermal throttling counter changed")
 result=dict(cpu=cpu,aa=a.aa,quick=a.quick,binary_sha256=[hashlib.sha256(pathlib.Path(b).read_bytes()).hexdigest() for b in bins],rows=rows,passed=all(r[m]['passed'] for r in rows for m in ('cli','runtime','batch')),noise_ok=all(r[m]['noise_ok'] for r in rows for m in ('cli','runtime','batch')))
 if a.aa and (result['binary_sha256'][0]!=result['binary_sha256'][1] or result['binary_sha256'][2]!=result['binary_sha256'][3]): raise ValueError('A/A binary mismatch')
 print(json.dumps(result,indent=2))
if __name__=='__main__':main()
