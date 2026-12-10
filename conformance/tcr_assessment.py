import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import afr_assessment
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"formal"))
import afr_audit
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    afr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('AFR_ACCEPTANCE_2972574.json'); m=load('TCR_2972575.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'TCR-{i:02}' for i in range(1,25)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972574.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='47779fcca9d00b482bc62ba664cb1680d850362803baf19e796332214254cf49','archive')
    require(a['source_archive_sha256']=='47f733c4e7ca3cd5bcdc83795d95d76624a8a79e2aa3e4a56214b8fb2eccc105','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==99,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==500,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode())
            require(len(rows)==101 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==692,'mode '+mode)
        e.formal_inventory(z,root)
        for stage,count in [('cpr',5),('uro',6),('ilc',9),('afr',8)]:
            require(z.read(stage+'-manifest.json')==(root/'formal'/(stage+'-manifest.json')).read_bytes(),'manifest '+stage)
            lines=z.read(stage+'-lean.log').decode().splitlines()
            require(lines[-1]==stage.upper()+' strict audit: '+str(count)+' exact theorem names and axiom sets PASS','audit '+stage)
            require(len(lines)==count+2 and all('does not depend on any axioms' in x for x in lines[1:-1]),'axioms '+stage)
        afr_audit.audit('\n'.join(z.read('afr-lean.log').decode().splitlines()[:-1]))
        require((a['formal'],a['axiom_free'])==(116,77),'formal totals')
        require(z.read('afr-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',88),('formal-tests.log',28)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    require(m['independent_approval'] is False and m['open_targets']==['GAP-01','GAP-02','GAP-03','GAP-09','GAP-10','PO-09'],'scope targets')
    print('TCR integrity PASS; AFR bound; GAP-01 GAP-02 GAP-03 GAP-09 GAP-10 PO-09 OPEN')
if __name__=='__main__': run()
