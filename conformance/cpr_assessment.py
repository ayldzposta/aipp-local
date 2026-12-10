import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    e.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('ECR6_ACCEPTANCE_2972570.json'); m=load('CPR_2972571.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'CPR-{i:02}' for i in range(1,25)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972570.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='ff22e2e313b682c472d7fe78b9508435030e5fc9d5f04387d660f3f8630258b3','archive')
    require(a['source_archive_sha256']=='332881a109b46ef74347f1c5672569c68e86c2500f1c45a4189ecad1008e2d73','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==74,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==452,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES: e.mode_count(z.read('msrv-'+mode+'.txt'))
        e.formal_inventory(z,root)
        require(z.read('ecr6-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',84),('formal-tests.log',20)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    print('CPR integrity PASS; ECR6 bound; GAP-11 PO-01 PO-02 OPEN')
if __name__=='__main__': run()
