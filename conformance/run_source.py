"""Run a future compiler adapter: adapter SOURCE_PATH must return 0 for accepted source, 1 for diagnostic rejection. Other codes are infrastructure errors. Adapter must not execute programs."""
import argparse,json,pathlib,subprocess,sys
p=pathlib.Path(__file__).parent
a=argparse.ArgumentParser();a.add_argument('--adapter',required=True);a.add_argument('--out',required=True);args=a.parse_args();results=[]
for c in json.loads((p/'source_manifest.json').read_text()):
 try:
  r=subprocess.run([args.adapter,str(p/c['path'])],capture_output=True,text=True,timeout=30); expected=0 if c['expected']=='accept' else 1; status='PASS' if r.returncode==expected else 'FAIL' if r.returncode in (0,1) else 'BLOCKED'; results.append(dict(id=c['id'],status=status,exit=r.returncode,stderr=r.stderr[:4000]))
 except (OSError,subprocess.TimeoutExpired) as e: results.append(dict(id=c['id'],status='BLOCKED',error=str(e)))
pathlib.Path(args.out).write_text(json.dumps(results,indent=2));sys.exit(0 if all(r['status']=='PASS' for r in results) else 1)
