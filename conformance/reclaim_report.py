import json,sys,statistics as s
from collections import defaultdict
rows=defaultdict(dict); timers=[]
for line in open(sys.argv[1]):
 r=json.loads(line)
 if 'timer_ns' in r: timers.append(r['timer_ns']);continue
 k=(r['size'],r['keep_pct'],r['round']); assert r['candidate'] not in rows[k];rows[k][r['candidate']]=r['collect_ns']
assert len(rows)==3000 and len(timers)==1000
out=[]
for n,pct in sorted({k[:2] for k in rows}):
 pairs=[v for k,v in rows.items() if k[:2]==(n,pct)];assert len(pairs)==100 and all(set(v)=={True,False} for v in pairs)
 a=s.median(v[False] for v in pairs);b=s.median(v[True] for v in pairs)
 out.append(dict(size=n,keep_pct=pct,reference_ns=a,candidate_ns=b,delta_pct=100*(b/a-1)))
print(json.dumps(dict(status='DIAGNOSTIC_ONLY',timer_median_ns=s.median(timers),rows=out),indent=2))
