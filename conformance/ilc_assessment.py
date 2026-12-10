import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import uro_assessment
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"formal"))
import uro_audit
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    uro_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('URO_FIX1_ACCEPTANCE_2972572.json'); m=load('ILC_2972573.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'ILC-{i:02}' for i in range(1,29)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972572-Fix1.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='04345be80574a4a1d49c4a8ac31f68543876e4275930be3e197993b75dcf4856','archive')
    require(a['source_archive_sha256']=='17db03446c8f9bb24103fde84d7faabde1633c10e5ced294edc4aa594ac3168b','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==88,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==476,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode())
            require(len(rows)==99 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==674,'mode '+mode)
        e.formal_inventory(z,root)
        require(z.read('uro-manifest.json')==(root/'formal/uro-manifest.json').read_bytes(),'CPR manifest')
        lines=z.read('uro-lean.log').decode().splitlines()
        require(lines[-1]=='URO strict audit: 6 exact theorem names and axiom sets PASS','CPR audit')
        uro_audit.audit('\n'.join(lines[:-1]))
        require(a['documentation_overlay']['URO-AUDIT-008']=='LOCAL_PASS_RECORDED_SCOPED' and a['documentation_overlay']['requirements']=={f'URO-{i:02}':'LOCAL_PASS_RECORDED_SCOPED' for i in range(4,24)},'overlay')
        require((a['formal'],a['axiom_free'])==(99,60) and m['independent_approval'] is False and m['open_targets']==['GAP-04','GAP-05','PO-05','PO-06','PO-07','PO-08'],'scope targets')
        require(z.read('uro-fix1-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',86),('formal-tests.log',24)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    require(m['fix1']['status']=='LOCAL_PENDING' and m['fix1']['candidate_sha256']==e.H((root/'formal/ILC.lean').read_bytes())=='affb6d45d408f7387f5a77c17c6d97f206db6b1a7cc963cd98804f07860ba719' and m['fix1']['public_theorems']==m['fix1']['expected_axiom_free']==9,'ILC Fix1 binding')
    require(a['documentation_overlay']['fix1']=='LOCAL_PASS_RECORDED_SCOPED','Fix1 overlay')
    print('ILC integrity PASS; URO Fix1 bound; GAP-04 GAP-05 PO-05 PO-06 PO-07 PO-08 OPEN')
if __name__=='__main__': run()
