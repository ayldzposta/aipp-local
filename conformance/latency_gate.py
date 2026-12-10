"""Three paired sessions, no outlier deletion. In-process and CLI measured separately."""
import argparse, os, pathlib, subprocess, tempfile, time, json, statistics, math, hashlib, random
p=argparse.ArgumentParser();p.add_argument('baseline');p.add_argument('candidate');p.add_argument('baseline_runner');p.add_argument('candidate_runner');p.add_argument('--cpu',type=int);a=p.parse_args()
allowed=os.sched_getaffinity(0);cpu=a.cpu if a.cpu is not None else max(allowed);os.sched_setaffinity(0,{cpu})
bins=[str(pathlib.Path(x).resolve()) for x in [a.baseline,a.candidate,a.baseline_runner,a.candidate_runner]]
workloads={
'scalar':('fn main(){var i=0;while i<4000{i+=1};print(i)}','4000\n'),
'allocation':('fn main(){var i=0;while i<4000{let x=[i];i+=1};print(i)}','4000\n'),
'cleanup':('fn main(){let keep=[42];defer{print(keep[0])};var i=0;while i<1000{let x=[i];i+=1}}','42\n'),
'nested':('fn main(){let keep=[[42]];var i=0;while i<1000{let x=[[i]];i+=1};print(keep[0][0])}','42\n'),
'calls':('fn f(x:Int)->Int{return x+1};fn main(){var i=0;while i<1000{i=f(i)};print(i)}','1000\n'),
'strings':('fn main(){var i=0;while i<1000{let x=trim(" a ");i+=1};print(i)}','1000\n'),
'long_lived':('fn main(){let keep=[42];var i=0;while i<4000{let x=[i];i+=1};print(keep[0])}','42\n'),
'mixed':('fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}','1000\n')}
def telemetry():
 paths=[pathlib.Path(f'/sys/devices/system/cpu/cpu{cpu}/cpufreq/scaling_cur_freq'),pathlib.Path(f'/sys/devices/system/cpu/cpu{cpu}/cpufreq/scaling_governor'),*pathlib.Path('/sys/class/thermal').glob('thermal_zone*/temp')];out={}
 for f in paths:
  try:out[str(f)]=f.read_text().strip()
  except OSError:out[str(f)]=None
 return out
def summary(x):return {'median':statistics.median(x),'p95':sorted(x)[math.ceil(.95*len(x))-1],'p99':sorted(x)[math.ceil(.99*len(x))-1]}
def gate(x,y):return all(y[k]<=x[k]*1.05 for k in ('median','p95'))
def call(cmd):return subprocess.run(cmd,capture_output=True,timeout=30,check=True)
rows=[];rng=random.Random(275)
with tempfile.TemporaryDirectory() as d:
 f=pathlib.Path(d)/'bench.aipp';expected=pathlib.Path(d)/'expected.txt'
 for session in range(3):
  for name,(src,out) in workloads.items():
   f.write_text(src);expected.write_text(out);before=telemetry();samples=[[],[]];startup=[[],[]];inner=[[],[],[]]
   for i in range(110):
    order=[0,1];rng.shuffle(order)
    for j in order:
     t=time.perf_counter_ns();r=call([bins[j],'run-mir',str(f)]);ns=time.perf_counter_ns()-t
     if r.stdout!=out.encode() or r.stderr:raise RuntimeError((name,j,r.stderr))
     t=time.perf_counter_ns();call([bins[j],'--version']);st=time.perf_counter_ns()-t
     if i>=10:samples[j].append(ns);startup[j].append(st)
   order=[0,1,2];rng.shuffle(order)
   for j in order:
    r=call([bins[2 if j==0 else 3],str(f),str(expected),'adaptive' if j==2 else 'fixed']);inner[j]=[json.loads(x)['ns'] for x in r.stdout.splitlines()];assert len(inner[j])==100
   med=list(map(summary,samples));ins=list(map(summary,inner));rows.append(dict(session=session,workload=name,cli=samples,startup=startup,in_process=inner,cli_stats=med,in_process_stats=ins,cli_pass=gate(*med),in_process_pass=gate(ins[0],ins[1]),adaptive_pass=gate(ins[1],ins[2]),telemetry_before=before,telemetry_after=telemetry()))
print(json.dumps(dict(cpu=cpu,binary_sha256=[hashlib.sha256(pathlib.Path(x).read_bytes()).hexdigest() for x in bins],rows=rows,passed=all(r['cli_pass'] and r['in_process_pass'] for r in rows)),indent=2))
raise SystemExit(0 if all(r['cli_pass'] and r['in_process_pass'] for r in rows) else 1)
