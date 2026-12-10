"""Diagnostic medians only; not a calibrated performance gate."""
import json,sys,statistics,pathlib
p=pathlib.Path(sys.argv[1]); out={}
for backend in ('default','arena'):
 rows=[json.loads(x) for x in (p/f'gc-phases-{backend}.jsonl').read_text().splitlines()]
 groups={}
 for r in rows:groups.setdefault((r['size'],r['keep_pct']),[]).append(r)
 assert set(groups)=={(n,k) for n in (8,24,128,1024) for k in (0,25,100)}
 assert all(len(v)==100 for v in groups.values())
 mixed=[json.loads(x) for x in (p/f'mixed-{backend}.jsonl').read_text().splitlines()];assert len(mixed)==30
 out[backend]={'micro':{f'{n}/{k}':{f:statistics.median(r[f] for r in v) for f in ('validation_ns','mark_ns','sweep_ns')} for (n,k),v in groups.items()},'mixed':{f:statistics.median(r[f] for r in mixed) for f in ('gc_ns','gc_sweep_ns','alloc_ns')}}
print(json.dumps({'status':'DIAGNOSTIC_ONLY','results':out},indent=2))
