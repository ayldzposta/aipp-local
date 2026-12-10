"""Actual compiler integration: verified snapshot, tamper and offline missing import."""
import pathlib,tempfile,json,sys,subprocess
from tbc2971 import sha,P,require
binary=str(pathlib.Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory() as td:
 p=pathlib.Path(td);(p/'main.aipp').write_text('import util\nfn main(){print(util.f())}\n');(p/'util.aipp').write_text('fn f()->Int{return 42}\n')
 def lock(names):
  data=json.dumps({'schema':1,'entry':'main.aipp','files':{n:sha((p/n).read_bytes()) for n in names}}).encode();(p/'aiplus.lock.json').write_bytes(data);return sha(data)
 def check(pin):return subprocess.run([sys.executable,str(P/'tbc2971.py'),'check','--binary',binary,'--root',td,'--lock-sha256',pin,'--binary-sha256',sha(pathlib.Path(binary).read_bytes())],capture_output=True,text=True,timeout=40)
 pin=lock(['main.aipp','util.aipp']);r=check(pin);require(r.returncode==0,r.stderr)
 (p/'util.aipp').write_text('fn f()->Int{return 99}\n');r=check(pin);require(r.returncode==1 and 'dependency hash mismatch' in r.stderr,r.stderr)
 pin=lock(['main.aipp']);r=check(pin);require(r.returncode==1 and 'MOD001' in r.stderr,r.stderr)
 print('locked compiler integration OK')
