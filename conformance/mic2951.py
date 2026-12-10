"""Candidate-only measurement; no normative PASS. Linux native launcher."""
import argparse,json,os,pathlib,random,statistics,subprocess,tempfile,math,platform
from npc295 import P,sha,build,summary,quantile
C=P/'conformance'
def verify_baseline(root):
    expected=json.loads((C/'MIC_BASELINE.json').read_text())
    actual={str(p.relative_to(root)):sha(p) for p in [root/'Cargo.toml',root/'Cargo.lock',*root.glob('src/**/*.rs')]}
    if actual!=expected: raise ValueError('baseline source mismatch')
    return actual

def launcher(path):
    subprocess.run(['cc','-O2','-Wall','-Wextra','-Werror',str(C/'mic_launcher.c'),'-o',str(path)],check=True)
    return path

def measure(exe,cmd,expected,folder):
    out=folder/'stdout';err=folder/'stderr'
    r=json.loads(subprocess.check_output([str(exe),str(out),str(err),*map(str,cmd)],timeout=15))
    if r['exit'] or out.read_bytes()!=expected or err.read_bytes(): raise RuntimeError('measurement oracle failed')
    if r['ns']<=0 or r['rss_bytes']<0: raise ValueError('invalid measurement')
    return r

def intervals(xs,seed=2951,draws=5000,alpha=.05/72):
    # Paired ratios, circular block bootstrap to retain short-range dependence.
    rng=random.Random(seed); n=len(xs); block=max(1,math.isqrt(n)); med=[];tail=[]
    for _ in range(draws):
        sample=[]
        while len(sample)<n:
            i=rng.randrange(n);sample.extend(xs[(i+j)%n] for j in range(block))
        sample=sample[:n];med.append(statistics.median(sample));tail.append(quantile(sample,.95))
    return {k:[quantile(v,alpha/2),quantile(v,1-alpha/2)] for k,v in [('median',med),('p95',tail)]}
def decision(aa,ab):
    a=intervals(aa);b=intervals(ab)
    calibrated=all(lo>=.97 and hi<=1.03 for lo,hi in a.values())
    status='INCONCLUSIVE'
    if calibrated:
        if all(hi<=1.05 for lo,hi in b.values()):status='CANDIDATE PASS'
        elif any(lo>1.05 for lo,hi in b.values()):status='CANDIDATE FAIL'
    return {'aa_ci':a,'ab_ci':b,'calibrated':calibrated,'status':status}
def crosscheck(exe,cmd,expected,t):
    native=measure(exe,cmd,expected,t)
    f=t/'gnu-time';p=subprocess.run(['/usr/bin/time','-f','%M','-o',str(f),*map(str,cmd)],capture_output=True,timeout=15)
    if p.returncode or p.stdout!=expected or p.stderr:raise RuntimeError('GNU time oracle failed')
    rss=int(f.read_text().strip())*1024
    return {'native':native['rss_bytes'],'gnu_time':rss,'within_tolerance':abs(native['rss_bytes']-rss)<=max(1024*1024,rss*.15)}
def telemetry():
    result={}
    for pattern in ("sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq","sys/devices/system/cpu/cpu*/cpufreq/scaling_governor","sys/class/thermal/thermal_zone*/temp"):
        for p in pathlib.Path("/").glob(pattern):
            try:result[str(p)]=p.read_text().strip()
            except OSError:pass
    return result
def main():
    a=argparse.ArgumentParser();a.add_argument('--baseline',type=pathlib.Path,required=True);a.add_argument('--out',type=pathlib.Path,required=True);a.add_argument('--cpu',type=int);a.add_argument('--max-samples',type=int,choices=[100,500,1000],default=1000);args=a.parse_args()
    if args.cpu is not None:os.sched_setaffinity(0,{args.cpu})
    args.out.parent.mkdir(parents=True,exist_ok=True)
    report={'status':'INCONCLUSIVE','scope':'development only','platform':platform.platform(),'telemetry_start':telemetry(),'page_cache':'uncontrolled','baseline_sources':verify_baseline(args.baseline.resolve()),'affinity':sorted(os.sched_getaffinity(0)),'workloads':{},'rss_crosscheck':{},'rust':subprocess.check_output(['rustc','+1.75.0','-Vv'],text=True)}
    def save():args.out.write_text(json.dumps(report,indent=2))
    try:
        with tempfile.TemporaryDirectory() as td:
            t=pathlib.Path(td);exe=launcher(t/'launcher');b,bt=build(args.baseline.resolve(),t/'baseline');c,ct=build(P,t/'candidate1');d,dt=build(P,t/'candidate2')
            report['build']={'baseline_sha256':sha(b),'candidate_sha256':sha(c),'repeat_sha256':sha(d),'byte_identical':sha(c)==sha(d),'build_ns':[bt,ct,dt],'binary_bytes':c.stat().st_size,'scope':'same host; cargo offline only'}
            report['launcher_sha256']=sha(exe);report['launcher_source_sha256']=sha(C/'mic_launcher.c')
            src=t/'hello.aipp';src.write_text('fn main(){print("hello")}\n');loop=t/'loop.aipp';loop.write_text('fn main(){var i=0;while i<1000 {i+=1};print(i)}\n')
            rng=random.Random(2951)
            for name,tail,expected in [('startup',['--version'],None),('hello_ast',['run',src],b'hello\n'),('hello_mir',['run-mir',src],b'hello\n'),('check',['check',src],b'semantic OK\n'),('loop_ast',['run',loop],b'1000\n'),('loop_mir',['run-mir',loop],b'1000\n')]:
                def oracle(bin):return expected if expected is not None else (b'aiplus 0.1.27-hotfix.10\n' if bin==b else b'aiplus 0.1.29-rc.5.1\n')
                def run(bin):return measure(exe,[bin,*tail],oracle(bin),t)
                for _ in range(5):run(b);run(c)
                report['rss_crosscheck'][name]=[crosscheck(exe,[c,*tail],oracle(c),t) for _ in range(3)]
                rows=[]; stages=[]
                for n in (100,500,1000):
                    if n>args.max_samples:break
                    for _ in range(len(rows),n):
                        order=['a','a2','b'];rng.shuffle(order);rows.append({'order':order,**{k:run(c if k=='b' else b) for k in order}})
                    result=decision([r['a2']['ns']/r['a']['ns'] for r in rows],[r['b']['ns']/r['a']['ns'] for r in rows]);stages.append({'n':n,**result})
                    if result['status']!='INCONCLUSIVE':break
                report['workloads'][name]={'rows':rows,'stages':stages,'telemetry':telemetry(),'candidate_ns':summary([r['b']['ns'] for r in rows]),'candidate_rss_bytes':summary([r['b']['rss_bytes'] for r in rows])};save()
    except Exception as e:report['error']=str(e);raise
    finally:save()
if __name__=='__main__':main()
