"""Explicit local Lean adversarial replay; not part of Python unit count."""
import tempfile,subprocess,sys
from pathlib import Path
import ftc_audit as a
raw=Path(sys.argv[1]).read_bytes()
with tempfile.TemporaryDirectory() as t:
    p=Path(t)/'FTC.lean'; p.write_text((a.ROOT/'RTR.lean').read_text()+'\n'+(a.ROOT/'ftc/FTC.lean').read_text())
    w=Path(t)/'w.tsv'
    for name,b in [('missing',raw.split(b'\n',1)[1]),('early',raw.replace(b'0\t0\t0\t0',b'0\t0\t0\t1',1)),('coordinated',raw.replace(b'2\t1\t1\t0',b'2\t2\t2\t0',1)),('trailing',raw+b'\n')]:
        w.write_bytes(b)
        q=subprocess.run(['lean','--run',str(p),str(w)],cwd=a.ROOT,capture_output=True,text=True,timeout=300)
        a.require(q.returncode!=0 and ('FTC row mismatch' in q.stdout+q.stderr or 'FTC trailing data' in q.stdout+q.stderr),name+' not rejected by checker')
        print(name+' PASS')
