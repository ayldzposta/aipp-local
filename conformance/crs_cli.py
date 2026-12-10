import pathlib,tempfile,json,sys,subprocess
from tbc2971 import sha,P,require,validate,decode
case=sys.argv[1]; binary=str(pathlib.Path(sys.argv[2]).resolve())
if case in ('grammar_valid','grammar_invalid'):
 g=decode((P/'R1_GRAMMAR.json').read_bytes())
 if case=='grammar_valid': require(validate(g),'grammar invalid')
 else:
  g['rules'][g['start']]=['ref','undefined_rule']
  try: validate(g)
  except ValueError: pass
  else: raise ValueError('invalid grammar accepted')
else:
 with tempfile.TemporaryDirectory() as td:
  p=pathlib.Path(td);(p/'main.aipp').write_text('import util\nfn main(){print(util.f())}\n');(p/'util.aipp').write_text('fn f()->Int{return 42}\n')
  names=['main.aipp'] if case=='missing' else ['main.aipp','util.aipp']
  data=json.dumps({'schema':1,'entry':'main.aipp','files':{n:sha((p/n).read_bytes()) for n in names}}).encode();(p/'aiplus.lock.json').write_bytes(data)
  if case=='tamper': (p/'util.aipp').write_text('fn f()->Int{return 99}\n')
  if case=='direct':
   r=subprocess.run([binary,'check-project',str(p/'main.aipp')],capture_output=True,text=True,timeout=30);require(r.returncode==1 and 'TBC002' in r.stderr,r.stderr)
  else:
   r=subprocess.run([sys.executable,str(P/'tbc2971.py'),'check','--binary',binary,'--root',td,'--lock-sha256',sha(data),'--binary-sha256',sha(pathlib.Path(binary).read_bytes())],capture_output=True,text=True,timeout=40)
   if case=='correct':require(r.returncode==0 and r.stdout=='project semantic OK\n',r.stderr)
   elif case=='missing':require(r.returncode==1 and 'MOD001' in r.stderr,r.stderr)
   elif case=='tamper':require(r.returncode==1 and 'dependency hash mismatch' in r.stderr,r.stderr)
   else:raise ValueError('unknown case')
print('CRS OK '+case)
