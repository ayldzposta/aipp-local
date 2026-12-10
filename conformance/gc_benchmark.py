"""Compare release binaries on the same workload; no automatic acceptance."""
import argparse, pathlib, tempfile, subprocess, time, statistics, json
p=argparse.ArgumentParser();p.add_argument("baseline");p.add_argument("candidate");a=p.parse_args()
with tempfile.TemporaryDirectory() as d:
 f=pathlib.Path(d)/"bench.aipp";f.write_text("fn main(){var i=0;while i<4000{let x=[i];i+=1};print(i)}")
 bins=[str(pathlib.Path(x).resolve()) for x in (a.baseline,a.candidate)];samples=[[],[]]
 for i in range(12):
  for j in (i%2,1-i%2):
   t=time.perf_counter();r=subprocess.run([bins[j],"run-mir",str(f)],capture_output=True,timeout=30);elapsed=time.perf_counter()-t
   if r.returncode or r.stdout!=b"4000\n" or r.stderr:raise RuntimeError(r.stderr)
   if i>=2:samples[j].append(elapsed)
 print(json.dumps({"samples_seconds":samples,"median_seconds":[statistics.median(x) for x in samples],"scope":"end-to-end process including lowering and verification"},indent=2))
