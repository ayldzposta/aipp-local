"""Alternating end-to-end benchmark; Linux GNU time peak RSS per process."""
import os, argparse,json,math,pathlib,statistics,subprocess,tempfile,time,hashlib
p=argparse.ArgumentParser();p.add_argument('baseline');p.add_argument('candidate');p.add_argument('--tolerance',type=float,default=5);p.add_argument("--cpu",type=int);a=p.parse_args()
if a.cpu is not None:
 if not hasattr(os,"sched_setaffinity") or a.cpu not in os.sched_getaffinity(0):p.error("CPU unavailable")
 os.sched_setaffinity(0,{a.cpu})
bins=[pathlib.Path(x).resolve() for x in (a.baseline,a.candidate)]
workloads={'scalar':('fn main(){var i=0;while i<4000{i+=1};print(i)}','4000\n'),'allocation':('fn main(){var i=0;while i<4000{let x=[i];i+=1};print(i)}','4000\n'),'cleanup':('fn main(){let keep=[42];defer{print(keep[0])};var i=0;while i<1000{let x=[i];i+=1}}','42\n')}
results={}
with tempfile.TemporaryDirectory() as d:
 for name,(source,expected) in workloads.items():
  f=pathlib.Path(d)/'bench.aipp';f.write_text(source);samples=[[],[]];rss=[[],[]]
  for i in range(35):
   for j in (i%2,1-i%2):
    cmd=[str(bins[j]),'run-mir',str(f)];t=time.perf_counter_ns();r=subprocess.run(cmd,capture_output=True,timeout=30);elapsed=time.perf_counter_ns()-t
    if r.returncode or r.stdout.decode()!=expected or r.stderr:raise RuntimeError((name,j,r.stderr))
    if i>=5:samples[j].append(elapsed)
  for j in [0,1]*5:
   r=subprocess.run(['/usr/bin/time','-f','%M','-o',str(pathlib.Path(d)/'rss'),str(bins[j]),'run-mir',str(f)],capture_output=True,timeout=30,check=True)
   if r.stdout.decode()!=expected or r.stderr:raise RuntimeError('RSS run mismatch')
   rss[j].append(int((pathlib.Path(d)/'rss').read_text()))
  med=[statistics.median(x) for x in samples];delta=(med[1]/med[0]-1)*100
  results[name]=dict(samples_ns=samples,median_ns=med,p95_ns=[sorted(x)[math.ceil(.95*len(x))-1] for x in samples],peak_rss_kib=rss,delta_percent=delta,passed=delta<=a.tolerance and sorted(samples[1])[28]<=sorted(samples[0])[28]*(1+a.tolerance/100))
print(json.dumps(dict(scope='end-to-end; RSS five separate runs per binary; median and P95 gates',binary_sha256=[hashlib.sha256(x.read_bytes()).hexdigest() for x in bins],tolerance_percent=a.tolerance,cpu_affinity=sorted(os.sched_getaffinity(0)) if hasattr(os,'sched_getaffinity') else None,results=results),indent=2))
raise SystemExit(0 if all(x['passed'] for x in results.values()) else 1)
