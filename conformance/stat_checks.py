import json,sys,pathlib,subprocess,time,random,statistics
from paired_gate import decision,compare

def tests():
 assert decision([[-2,2]]*3,True)=='PASS'
 assert decision([[-4,2]]*3,True)=='INCONCLUSIVE'
 assert decision([[4,5]]*3,True)=='FAIL'
 assert decision([[-5,-4]]*3,True)=='FAIL'
 assert decision([[4,6]]*3,False)=='INCONCLUSIVE'
 assert decision([[6,7]]*3,False)=='FAIL'
 assert decision([[-20,5]]*3,False)=='PASS'
 a=[100]*100
 assert compare(a,a,1,5,True,500)['passed']
 assert compare(a,[104]*100,1,5,True,500)['status']=='FAIL'
 print('9 statistical assertions PASS')
def startup(bins):
 rng=random.Random(15);samples=[[] for _ in bins]
 for _ in range(110):
  order=list(range(len(bins)));rng.shuffle(order)
  for j in order:
   t=time.perf_counter_ns();subprocess.run([bins[j],'--version'],check=True,capture_output=True,timeout=10);ns=time.perf_counter_ns()-t
   if _>=10:samples[j].append(ns)
 print(json.dumps(dict(kind='startup proxy; not subtracted from CLI',samples=samples,median_ns=[statistics.median(x) for x in samples])))
def gc(folder):
 for backend in ('default','arena'):
  for kind in ('gc-phases','mixed'):
   rows=[json.loads(x) for x in (pathlib.Path(folder)/f'{kind}-{backend}.jsonl').read_text().splitlines()];assert rows
   if kind=='mixed':
    for r in rows:
     assert r['collections']>0 and sum(r[k] for k in ('gc_validation_ns','gc_mark_ns','gc_sweep_ns'))<=r['gc_ns']
 print('GC evidence structure PASS')
if __name__=='__main__':
 if sys.argv[1]=='test':tests()
 elif sys.argv[1]=='startup':startup(sys.argv[2:])
 elif sys.argv[1]=='gc':gc(sys.argv[2])
