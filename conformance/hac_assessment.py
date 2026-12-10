import hashlib,json,zipfile,re
from pathlib import Path
import ira_assessment
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
def require(ok,msg):
    if not ok: raise ValueError(msg)
def scope(m):
    require(m['formal_baseline']==71 and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['gaps_closed']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'HAC-{i:02}' for i in range(1,23)],'inventory')
def run(root=ROOT):
    ira_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    scope(load('HAC_2972567.json')); a=load('IRA_ACCEPTANCE_2972566.json')
    p=root/'audit-history/aiplus-evidence-2972566-Complete.zip'
    require(H(p.read_bytes())==a['evidence_archive_sha256']=="f843ec236a6f019262d0629ea2e4b717cadc5a89b6c4ffcec24ca285dff7253f",'archive')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED','acceptance')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'CRC')
        require(a['evidence_files_sha256']=={n:H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'evidence hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(a['source_sha256'])==410,'source inventory')
        for n,h in a['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((root/n).read_bytes())==h,'drift '+n)
        require(at['exit_code']==2 and at['evidence_integrity_checked'] is True and at['binding']==a['atomic_binding'],'atomic')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(H(z.read(n))==h,'mode hash')
        require(len(r['results'])==298 and all(x['status']=='PASS' for x in r['results']),'functional')
        require(z.read('ira-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
    print('HAC integrity PASS; IRA bound; gaps OPEN')
if __name__=='__main__': run()
