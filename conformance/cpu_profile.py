"""Opt-in CPU profile. Root writes only fixed sysfs paths; child runs unprivileged."""
import pathlib as p,json,sys,os,subprocess,signal,pwd,tempfile,fcntl
root=p.Path('/sys/devices/system/cpu'); state=p.Path('/var/lib/aiplus-cpu-profile'); journal=state/'recovery.json'
def put(path,value):p.Path(path).write_text(str(value))
def snapshot(paths):return {str(x):p.Path(x).read_text().strip() for x in paths}
def save(path,data):
 with tempfile.NamedTemporaryFile(mode='w',dir=path.parent,delete=False) as f:
  json.dump(data,f,indent=2);f.flush();os.fsync(f.fileno());name=f.name
 os.replace(name,path)
def restore():
 data=json.loads(journal.read_text());original=data['original'];errors=[]
 # Bring sibling online before restoring policies; widen max before raising min.
 paths=sorted(original,key=lambda x:0 if x.endswith('/online') else 1 if x.endswith('/no_turbo') else 2 if x.endswith('/scaling_max_freq') else 3 if x.endswith('/scaling_min_freq') else 4)
 for path in paths:
  try:
   if path.endswith('/scaling_max_freq'):
    low=p.Path(path).with_name('scaling_min_freq')
    if int(low.read_text())>int(original[path]):put(low,original[path])
   put(path,original[path])
  except OSError as e:errors.append(str(e))
 actual=snapshot(original);ok=actual==original and not errors
 save(state/'cpu-restored.json',actual);save(state/'cpu-restore-verification.json',dict(passed=ok,errors=errors,expected=original,actual=actual))
 if not ok:raise RuntimeError('CPU restore mismatch; recovery journal retained')
 journal.unlink()
def main():
 if os.geteuid()!=0:raise SystemExit('root required')
 state.mkdir(mode=0o700,exist_ok=True)
 if state.is_symlink() or state.stat().st_uid!=0 or state.stat().st_mode&0o077:raise RuntimeError('unsafe state directory')
 with (state/'lock').open('a') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if sys.argv[1]=='restore':restore();return 0
  if journal.exists():raise RuntimeError('pending recovery: run restore first')
  if sys.argv[1]!='run':raise ValueError('run or restore required')
  cpu=int(sys.argv[2]);user=os.environ['SUDO_USER'];account=pwd.getpwnam(user);cmd=sys.argv[3:];policy=root/f'cpu{cpu}/cpufreq'
  if account.pw_uid==0 or not cmd:raise ValueError('non-root user and command required')
  siblings=(root/f'cpu{cpu}/topology/thread_siblings_list').read_text().strip().split(',')
  if len(siblings)!=2 or str(cpu) not in siblings:raise ValueError('unsupported SMT topology')
  other=int(next(x for x in siblings if x!=str(cpu)))
  if other==0:raise ValueError('cannot offline CPU0')
  changes={str(root/'intel_pstate/no_turbo'):'1',str(policy/'scaling_governor'):'performance',str(policy/'scaling_max_freq'):'3400000',str(policy/'scaling_min_freq'):'3400000',str(root/f'cpu{other}/online'):'0'}
  original=snapshot([*changes,*[f for policy_dir in (root/"cpufreq").glob("policy*") for f in (policy_dir/"scaling_min_freq",policy_dir/"scaling_max_freq",policy_dir/"scaling_governor")]])
  if original[str(policy/'scaling_min_freq')]==original[str(policy/'scaling_max_freq')] or original[str(root/'intel_pstate/no_turbo')]=='1' or original[str(root/f'cpu{other}/online')]!='1':raise RuntimeError('pre-modified CPU profile: restore normal settings first')
  save(state/'cpu-original.json',original);save(journal,dict(original=original));child=None
  def stop(sig,frame):raise KeyboardInterrupt
  for sig in (signal.SIGTERM,signal.SIGHUP,signal.SIGINT):signal.signal(sig,stop)
  try:
   for path,value in changes.items():put(path,value)
   applied=snapshot(changes);save(state/'cpu-applied.json',applied)
   if applied!=changes:raise RuntimeError('profile mismatch')
   env={'HOME':account.pw_dir,'USER':user,'LOGNAME':user,'PATH':account.pw_dir+'/.cargo/bin:/usr/local/bin:/usr/bin:/bin','AIPLUS_BENCH_CPU':str(cpu)}
   child=subprocess.Popen(cmd,user=account.pw_uid,group=account.pw_gid,extra_groups=os.getgrouplist(user,account.pw_gid),env=env,start_new_session=True)
   return child.wait()
  finally:
   for sig in (signal.SIGTERM,signal.SIGHUP,signal.SIGINT):signal.signal(sig,signal.SIG_IGN)
   if child and child.poll() is None:
    os.killpg(child.pid,signal.SIGTERM)
    try:child.wait(timeout=10)
    except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);child.wait()
   restore()
if __name__=='__main__':sys.exit(main())
