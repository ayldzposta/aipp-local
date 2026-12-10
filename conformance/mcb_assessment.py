import json,zipfile,hashlib
from pathlib import Path
import ecr9_assessment as e
ROOT=e.ROOT
H=e.H
def run():
    e.run()
    a=json.loads((ROOT/'conformance/ECR9_ACCEPTANCE_2972586.json').read_text())
    p=ROOT/'audit-history/aiplus-evidence-2972586.zip'
    e.require(H(p.read_bytes())==a['evidence_sha256']=="71081907d84c46e8e41a2ac09970c6a8c2e62796ca415b79092a6ea933b04c59",'archive pin')
    with zipfile.ZipFile(p) as z:
        prefix='aiplus-evidence-2972586/'
        e.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())) and all(n.startswith(prefix) for n in z.namelist()),'archive structure')
        files={n[len(prefix):]:z.read(n) for n in z.namelist() if not n.endswith('/')}
    pairs=[l.split('  ',1) for l in files['SHA256SUMS'].decode().splitlines()]
    sums={n.removeprefix('./'):h for h,n in pairs}
    e.require(len(pairs)==len(sums)==159 and sums=={n:H(b) for n,b in files.items() if n!='SHA256SUMS'},'hash coverage')
    report=json.loads(files['gate/report.json']); atomic=json.loads(files['REQUIREMENT_STATUS.json'])
    e.require(report['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==612,'source binding')
    for n,h in a['source_sha256'].items():
        if n not in e.EXCEPT: e.require(H((ROOT/n).read_bytes())==h,'source drift '+n)
    e.require(atomic['binding']==a['atomic_binding'] and a['acceptance']=='ACCEPTED_SCOPED','acceptance')
    m=json.loads((ROOT/'conformance/MCB_2972587.json').read_text())
    e.require(m['production_approval']=='BLOCKED' and m['universal_correspondence']=='OPEN' and m['independent_approval'] is False and m['gaps_closed']==m['production_po_closed']==m['normative_promotion']==0,'scope')
    print('MCB baseline integrity PASS; universal correspondence OPEN')
if __name__=='__main__': run()
