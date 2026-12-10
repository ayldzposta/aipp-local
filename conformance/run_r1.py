"""Run concrete source fixtures, not the entire proposed RTM."""
import argparse, json, pathlib, subprocess, hashlib, platform, re
p=pathlib.Path(__file__).resolve().parent
ap=argparse.ArgumentParser();ap.add_argument('binary',type=pathlib.Path);ap.add_argument('--out',type=pathlib.Path,default=pathlib.Path('r1-results.json'));a=ap.parse_args();binary=a.binary.resolve()
rows=[]
for case in json.loads((p/'source_manifest.json').read_text()):
    r=dict(case)
    try:
        x=subprocess.run([str(binary),'check',str(p/case['path'])],capture_output=True,text=True,timeout=10)
        diagnostic=re.findall(r'\b(?:LEX|PAR|SEM)\d{3}\b',x.stderr)
        actual='accept' if x.returncode==0 and x.stdout=='semantic OK\n' and not x.stderr else 'reject' if x.returncode==1 and not x.stdout and diagnostic==[case.get('diagnostic')] else 'invalid'
        r.update(status='PASS' if actual==case['expected'] else 'FAIL',actual=actual,exit=x.returncode,stdout=x.stdout,stderr=x.stderr)
    except (OSError,subprocess.TimeoutExpired) as e:r.update(status='BLOCKED',error=str(e))
    rows.append(r)
report={'platform':platform.platform(),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest() if binary.is_file() else None,'scope':'Concrete source acceptance fixtures only','results':rows}
a.out.write_text(json.dumps(report,indent=2));print({s:sum(r['status']==s for r in rows) for s in ('PASS','FAIL','BLOCKED')});raise SystemExit(not all(r['status']=='PASS' for r in rows))
