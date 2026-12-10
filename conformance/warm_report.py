import json,sys,statistics,collections,random,math
rows=collections.defaultdict(dict)
for line in open(sys.argv[1]):
 r=json.loads(line); k=tuple(r[x] for x in ('n','pct','cycles','mode')); rows[k][r['round'],r['candidate']]=r
rng=random.Random(2720)
def q(a,p):return sorted(a)[math.ceil(len(a)*p)-1]
def delta(a,b,p):return 100*(q(b,p)/max(1,q(a,p))-1)
out=[]
for k,v in sorted(rows.items()):
 assert len(v)==200
 a=[v[i,False] for i in range(10,110)];b=[v[i,True] for i in range(10,110)]
 result=dict(zip(('n','pct','cycles','mode'),k))
 for metric in ('gc','total'):
  x=[r[metric] for r in a];y=[r[metric] for r in b];stats={}
  for p in (.5,.95,.99):
   d=delta(x,y,p); boot=[]
   for _ in range(500):
    ix=rng.choices(range(100),k=100);boot.append(delta([x[i] for i in ix],[y[i] for i in ix],p))
   stats[str(p)]={'delta':d,'ci':[q(boot,.025),q(boot,.975)]}
  result[metric]=stats
 result['free_capacity']=[max(r['free_capacity'] for r in a),max(r['free_capacity'] for r in b)]
 out.append(result)
assert len(out)==320
print(json.dumps({'status':'DIAGNOSTIC_ONLY','rows':out},indent=2))
