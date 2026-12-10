import json,sys,statistics as s,math
from collections import defaultdict
pairs=defaultdict(dict)
for line in open(sys.argv[1]):
 r=json.loads(line);k=tuple(r[x] for x in ('payload','size','keep_pct','mode','round'));assert r['candidate'] not in pairs[k];pairs[k][r['candidate']]=r['ns']
assert len(pairs)==90000
rows=defaultdict(list)
for k,v in pairs.items():
 assert set(v)=={True,False};rows[k[:-1]].append((v[False],v[True]))
def q(x,p):return sorted(x)[math.ceil(len(x)*p)-1]
out=[]
for k,v in sorted(rows.items()):
 assert len(v)==200;a,b=zip(*v);d=[100*(f(b)/f(a)-1) for f in (s.median,lambda x:q(x,.95),lambda x:q(x,.99))];out.append(dict(zip(('payload','size','keep_pct','mode'),k),reference_ns=s.median(a),candidate_ns=s.median(b),median_pct=d[0],p95_pct=d[1],p99_pct=d[2],screen=all(abs(x)<=3 for x in d) if k[3]=='aa' else all(x<=5 for x in d)))
print(json.dumps(dict(status='DIAGNOSTIC_ONLY',aa_screen_pass=sum(r['screen'] for r in out if r['mode']=='aa'),rows=out),indent=2))
