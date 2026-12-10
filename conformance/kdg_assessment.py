import json,hashlib,zipfile
from pathlib import Path
import ecr8_assessment
ROOT=Path(__file__).resolve().parents[1]
require=ecr8_assessment.require
H=lambda b:hashlib.sha256(b).hexdigest()
def run(root=ROOT):
    ecr8_assessment.run(root)
    a=json.loads((root/'conformance/ECR8_ACCEPTANCE_2972582.json').read_text())
    m=json.loads((root/'conformance/KDG_2972583.json').read_text())
    require(m['production_approval']=='BLOCKED' and m['gaps_closed']==m['normative_promotion']==0 and m['independent_approval'] is False and m['production_po_closed']==0,'scope')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED' and a['independent_approval'] is False and (a['accepted'],a['partial'])==(17,7),'acceptance')
    p=root/'audit-history/aiplus-evidence-2972582.zip'
    require(H(p.read_bytes())==a['evidence_archive_sha256']=='cfd298ba3a734099d035ae79e95d7f97d2bfc88fb9cfef1ba54d5aad7664dd67','archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==141,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==584,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((root/n).read_bytes())==h,'drift '+n)
        require(at['binding']==a['atomic_binding'],'atomic record')
    print('KDG baseline integrity PASS; ECR8 bound; graph LOCAL_PENDING; production BLOCKED')
if __name__=='__main__': run()
