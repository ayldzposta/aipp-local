"""Offline retrospective replay, NumPy required; no normative approval."""
import numpy as np
import json, pathlib, hashlib, math, argparse, collections
P=pathlib.Path(__file__).resolve().parent
NAMES=('startup','hello_ast','hello_mir','check','loop_ast','loop_mir')
def check(ok,msg):
    if not ok: raise ValueError(msg)
def q(x):
    return np.stack([np.median(x,axis=-2),np.sort(x,axis=-2)[...,math.ceil(x.shape[-2]*.95)-1,:]],axis=-2)
def estimate(x,draws=50000):
    n=len(x); block=math.isqrt(n); rng=np.random.default_rng(2952); samples=[]; point=q(x)
    for start in range(0,draws,128):
        size=min(128,draws-start); idx=(rng.integers(0,n,(size,math.ceil(n/block),1))+np.arange(block))%n
        z=q(x[idx.reshape(size,-1)[:,:n]]); samples.append(z[:,:,1:]/z[:,:,:1])
    alpha=.05/72; ci=np.quantile(np.concatenate(samples),[alpha/2,1-alpha/2],axis=0); aa=ci[:,:,0]; ab=ci[:,:,1]
    calibrated=bool(np.all(aa[0]>=.97) and np.all(aa[1]<=1.03))
    status='INCONCLUSIVE' if not calibrated else ('CANDIDATE PASS' if np.all(ab[1]<=1.05) else 'CANDIDATE FAIL' if np.any(ab[0]>1.05) else 'INCONCLUSIVE')
    return dict(point=(point[:,1:]/point[:,:1]).tolist(),ci=ci.tolist(),calibrated=calibrated,status=status,block=block,draws=draws,alpha=alpha)
def replay(path):
    data=path.read_bytes(); raw=json.loads(data); check(not raw.get('error') and set(raw['workloads'])==set(NAMES),'incomplete workloads'); check(raw['baseline_sources']==json.loads((P/'MIC_BASELINE.json').read_text()),'baseline mismatch'); check(raw['launcher_source_sha256']==hashlib.sha256((P/'mic_launcher.c').read_bytes()).hexdigest(),'launcher mismatch'); result={}; total=0
    for name in NAMES:
        w=raw['workloads'][name]; rows=w['rows']; check(len(rows) in (100,500,1000),'sample count'); values=[]; positions=[[],[],[]]
        for r in rows:
            check(sorted(r['order'])==['a','a2','b'],'order'); v=[]
            for k in ('a','a2','b'):
                m=r[k]; check(type(m['ns']) is int and m['ns']>0 and type(m['rss_bytes']) is int and m['rss_bytes']>=0 and m['exit']==0,'invalid observation'); v.append(m['ns'])
            positions[r['order'].index('b')].append(r['b']['ns']); values.append(v)
        x=np.array(values,dtype=float); total+=x.size; e=estimate(x); e['n']=len(rows); e['order_counts']=dict(collections.Counter(','.join(r['order']) for r in rows)); e['candidate_position_medians_ns']=[float(np.median(v)) if v else None for v in positions]; result[name]=e
    rss=[]
    for name in NAMES:
        checks=raw['rss_crosscheck'][name]; check(len(checks)==3,'RSS count')
        for r in checks:
            a,b=r['native'],r['gnu_time']; check(min(a,b)>0,'RSS value'); ok=abs(a-b)<=max(1048576,b*.15); check(ok==r['within_tolerance'],'RSS flag'); rss.append(ok)
    b=raw['build']; same=b['candidate_sha256']==b['repeat_sha256']; check(same==b['byte_identical'],'build flag')
    return dict(input_sha256=hashlib.sha256(data).hexdigest(),numpy=np.__version__,seed=2952,axes='ci: lower/upper, median/p95, AA/AB',observations=total,workloads=result,rss_pass=sum(rss),rss_total=len(rss),local_build_match=same,measured_version='0.1.29-rc.5.1',normative_pass=False,performance_blocker='OPEN',status='RETROSPECTIVE CANDIDATE ONLY')
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('input',type=pathlib.Path);p.add_argument('--out',required=True,type=pathlib.Path);a=p.parse_args();a.out.write_text(json.dumps(replay(a.input),indent=2,allow_nan=False)+'\n')
