import hashlib,json,re,zipfile
from pathlib import Path
import ctr_assessment
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
def require(ok,msg):
    if not ok: raise ValueError(msg)
def scope(m):
    require(m['production_correspondence']=='OPEN' and m['production_approval']=='BLOCKED' and m['gaps_closed']==m['normative_promotion']==0 and m['formal_baseline']==67,'unsafe promotion')
    require([x['id'] for x in m['requirements']]==[f'IRA-{i:02}' for i in range(1,21)],'requirements')
def run(root=ROOT):
    ctr_assessment.run(root)
    load=lambda n:json.loads((root/n).read_text())
    a=load('conformance/CTR_FIX1_ACCEPTANCE_2972565.json');scope(load('conformance/IRA_2972566.json'))
    p=root/'audit-history/aiplus-evidence-2972565-Fix1.zip'
    require(H(p.read_bytes())==a['evidence_archive_sha256']=='a7dff17b42d82d976730864d67139bbc81b7e027a0bcadb728360a6f2f3472b0','archive binding')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED' and a['independent_approval'] is False,'acceptance scope')
    with zipfile.ZipFile(p) as z:
        pre='aiplus-evidence-2972565-Fix1/';read=lambda n:z.read(pre+n)
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive integrity')
        require(a['evidence_files_sha256']=={n[len(pre):]:H(z.read(n)) for n in z.namelist() if not n.endswith('/')},'file binding')
        r=json.loads(read('gate/report.json')); at=json.loads(read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==398,'baseline inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((root/n).read_bytes())==h,'baseline drift '+n)
        require(at['exit_code']==2 and at['evidence_integrity_checked'] is True and at['gate']=='APPROVAL BLOCKED','atomic scope')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(read('gate/'+n))==at['provenance'][k],'provenance')
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(H(read(n))==h,'mode provenance')
        require(read('ctr-fix1-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','full exit')
        require(len(r['results'])==298 and all(x['status']=='PASS' for x in r['results']),'functional')
        for mode in ('default','arena','reserve','all_dead','combined'):
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',read('msrv-'+mode+'.txt').decode());require(sum(int(x[1]) for x in rows)==629 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows),'Rust mode')
    print('IRA integrity PASS; CTR Fix1 bound; GAP-08 GAP-11 PO-03 PO-04 OPEN')
if __name__=='__main__': run()
