import json,sys,statistics,collections
rows=collections.defaultdict(dict)
for line in open(sys.argv[1]):
 r=json.loads(line);k=(r['size'],r['keep_pct'],r['round']);assert r['batch'] not in rows[k];rows[k][r['batch']]=r
assert set(rows)=={(n,p,r) for n in (8,24,31,32,33,128) for p in (0,25,50,75,100) for r in range(10,110)}
assert all(set(v)=={True,False} for v in rows.values())
out={}
for n,p,_ in rows:
 k=f'{n}/{p}'
 if k in out:continue
 pairs=[v for (a,b,_),v in rows.items() if (a,b)==(n,p)]
 fields=[f for f in pairs[0][False] if f.endswith('_ns')]
 out[k]={str(mode):{f:statistics.median(v[mode][f] for v in pairs) for f in fields} for mode in (False,True)}
print(json.dumps({'status':'DIAGNOSTIC_ONLY','pairs':len(rows),'groups':out,'warning':'Instrumented timings include per-object timer overhead; baseline is forward sweep, not exact v2716 small-heap path.'},indent=2))
