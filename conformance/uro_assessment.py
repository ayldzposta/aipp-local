import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import cpr_assessment
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"formal"))
import cpr_audit
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    cpr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('CPR_ACCEPTANCE_2972571.json'); m=load('URO_2972572.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'URO-{i:02}' for i in range(1,27)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972571.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='e8b8b8370b641e7d806d7b1edc88045aa16add06b1b6a3398570f9376dacf571','archive')
    require(a['source_archive_sha256']=='4d43cb71b8b7cb6a4d9f07b4b9bae4a705eebe44d7d4a09bff55ac2bc2de4d5f','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==81,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==464,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode())
            require(len(rows)==98 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==664,'mode '+mode)
        e.formal_inventory(z,root)
        require(z.read('cpr-manifest.json')==(root/'formal/cpr-manifest.json').read_bytes(),'CPR manifest')
        lines=z.read('cpr-lean.log').decode().splitlines()
        require(lines[-1]=='CPR strict audit: 5 exact theorem names and axiom sets PASS','CPR audit')
        cpr_audit.audit('\n'.join(lines[:-1]))
        require(a['documentation_overlay']['CPR-AUDIT-008']=='LOCAL_PASS_RECORDED_SCOPED' and a['documentation_overlay']['requirements']=={f'CPR-{i:02}':'LOCAL_PASS_RECORDED_SCOPED' for i in range(4,22)},'overlay')
        require((a['formal'],a['axiom_free'])==(93,54) and m['independent_approval'] is False and m['open_targets']==['GAP-08','PO-03','PO-04','GAP-11','PO-01','PO-02'],'scope targets')
        require(z.read('cpr-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',85),('formal-tests.log',22)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    require(m['fix1']['status']=='LOCAL_PENDING' and m['fix1']['fixed_test_sha256']==e.H((root/'tests/uro2972572.rs').read_bytes()),'Fix1 binding')
    print('URO integrity PASS; CPR bound; GAP-08 PO-03 PO-04 OPEN')
if __name__=='__main__': run()
