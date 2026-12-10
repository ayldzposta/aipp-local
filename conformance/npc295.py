"""Linux candidate measurements; never grants normative approval."""
import argparse, hashlib, json, os, pathlib, platform, random, resource, statistics, subprocess, tempfile, time, math
P=pathlib.Path(__file__).resolve().parents[1]
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def quantile(xs,q): return sorted(xs)[math.ceil(len(xs)*q)-1]
def summary(xs): return {'median':statistics.median(xs),'p95':quantile(xs,.95),'p99':quantile(xs,.99)}
def classify(aa,ab):
    # Conservative empirical screen, not a confidence interval.
    calibrated=all(abs(x-1)<=.03 for x in (statistics.median(aa),quantile(aa,.95),quantile(aa,.05)))
    return 'INCONCLUSIVE' if not calibrated else 'CANDIDATE PASS' if statistics.median(ab)<=1.05 and quantile(ab,.95)<=1.05 else 'CANDIDATE FAIL'
def measure(cmd,expected):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        start=time.monotonic_ns(); p=subprocess.Popen(cmd,stdout=out,stderr=err)
        try:
            # wait4 supplies per-child RSS, unlike cumulative RUSAGE_CHILDREN.
            deadline=time.monotonic()+10
            while True:
                pid,status,usage=os.wait4(p.pid,os.WNOHANG)
                if pid: break
                if time.monotonic()>deadline: raise TimeoutError(str(cmd))
                time.sleep(.0001)
            p.returncode=os.waitstatus_to_exitcode(status)
        finally:
            if p.returncode is None: p.kill();p.wait()
        elapsed=time.monotonic_ns()-start;out.seek(0);err.seek(0)
        if p.returncode or out.read()!=expected or err.read(): raise RuntimeError('measurement oracle failed: '+str(cmd))
        return {'ns':elapsed,'rss_bytes':usage.ru_maxrss*1024}
def build(root,target):
    env=dict(os.environ,CARGO_TARGET_DIR=str(target),CARGO_INCREMENTAL='0',RUSTFLAGS='--remap-path-prefix='+str(root)+'=/aiplus --remap-path-prefix='+str(target)+'=/target',SOURCE_DATE_EPOCH='0')
    start=time.monotonic_ns();subprocess.run(['cargo','+1.75.0','build','--release','--locked','--offline'],cwd=root,env=env,check=True,timeout=600)
    return target/'release/aiplus',time.monotonic_ns()-start
def main():
    a=argparse.ArgumentParser();a.add_argument('--baseline',type=pathlib.Path,required=True);a.add_argument('--out',type=pathlib.Path,required=True);a.add_argument('--samples',type=int,default=30);a.add_argument('--cpu',type=int);args=a.parse_args()
    if not 30<=args.samples<=1000: a.error('samples must be 30..1000')
    if platform.system()!='Linux': a.error('Linux required')
    if args.cpu is not None: os.sched_setaffinity(0,{args.cpu})
    args.out.parent.mkdir(parents=True,exist_ok=True)
    report={'status':'INCONCLUSIVE','scope':'R1 development observations; BEN-001 startup/RSS/size targets R2; no normative approval','platform':platform.platform(),'cpu_affinity':sorted(os.sched_getaffinity(0)),'cpuinfo':pathlib.Path('/proc/cpuinfo').read_text(),'rust':subprocess.check_output(['rustc','+1.75.0','-Vv'],text=True),'network':'Cargo offline only; OS network isolation not verified','page_cache':'uncontrolled','samples':args.samples,'workloads':{}}
    def telemetry():
        return {str(p):p.read_text().strip() for pat in ('/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor','/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq','/sys/class/thermal/thermal_zone*/temp') for p in pathlib.Path('/').glob(pat[1:]) if p.is_file()}
    try:
        with tempfile.TemporaryDirectory() as td:
            t=pathlib.Path(td); b,bt=build(args.baseline.resolve(),t/'baseline'); c,ct=build(P,t/'candidate1'); d,dt=build(P,t/'candidate2')
            report['build']={'baseline_sha256':sha(b),'candidate_sha256':sha(c),'repeat_sha256':sha(d),'byte_identical':sha(c)==sha(d),'build_ns':[bt,ct,dt],'binary_bytes':c.stat().st_size,'flags':'release, locked, offline, remapped paths, incremental=0'}
            src=t/'hello.aipp';src.write_text('fn main(){print("hello")}\n'); loop=t/'loop.aipp';loop.write_text('fn main(){var i=0;while i<1000 {i+=1};print(i)}\n')
            rng=random.Random(295)
            for name,tail,expected in [('startup',['--version'],None),('hello_ast',['run',str(src)],b'hello\n'),('hello_mir',['run-mir',str(src)],b'hello\n'),('check',['check',str(src)],b'semantic OK\n'),('loop_ast',['run',str(loop)],b'1000\n'),('loop_mir',['run-mir',str(loop)],b'1000\n')]:
                def run(bin): return measure([str(bin),*tail],expected if expected is not None else subprocess.check_output([str(bin),'--version']))
                for _ in range(5): run(b);run(c)
                rows=[]
                for i in range(args.samples):
                    order=['a','a2','b'];rng.shuffle(order); vals={k:run(c if k=='b' else b) for k in order};rows.append({'order':order,**vals})
                aa=[r['a2']['ns']/r['a']['ns'] for r in rows];ab=[r['b']['ns']/r['a']['ns'] for r in rows]
                report['workloads'][name]={'rows':rows,'aa':summary(aa),'ab':summary(ab),'candidate_ns':summary([r['b']['ns'] for r in rows]),'candidate_rss_bytes':summary([r['b']['rss_bytes'] for r in rows]),'screen':classify(aa,ab),'telemetry':telemetry()}
                args.out.write_text(json.dumps(report,indent=2))
    except Exception as e: report['error']=str(e);raise
    finally: args.out.write_text(json.dumps(report,indent=2))
if __name__=='__main__': main()
