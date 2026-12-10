import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import ilc_assessment
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"formal"))
import ilc_audit
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    ilc_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('ILC_FIX1_ACCEPTANCE_2972573.json'); m=load('AFR_2972574.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'AFR-{i:02}' for i in range(1,25)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972573-Fix1.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='21883ca680da992f7891974b07aee38ff7988b361402cc926a6ca88e9de7624e','archive')
    require(a['source_archive_sha256']=='467a5e663e12dad3aa847195d306664718a8fdc6958fb738f8d9b500fc1a8901','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==94,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==488,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode())
            require(len(rows)==100 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==684,'mode '+mode)
        e.formal_inventory(z,root)
        for stage,count in [('cpr',5),('uro',6),('ilc',9)]:
            require(z.read(stage+'-manifest.json')==(root/'formal'/(stage+'-manifest.json')).read_bytes(),'manifest '+stage)
            lines=z.read(stage+'-lean.log').decode().splitlines()
            require(lines[-1]==stage.upper()+' strict audit: '+str(count)+' exact theorem names and axiom sets PASS','audit '+stage)
            require(len(lines)==count+2 and all('does not depend on any axioms' in x for x in lines[1:-1]),'axioms '+stage)
        ilc_audit.audit('\n'.join(z.read('ilc-lean.log').decode().splitlines()[:-1]))
        require((a['formal'],a['axiom_free'])==(108,69),'formal totals')
        require(z.read('ilc-fix1-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',87),('formal-tests.log',26)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    require(a['documentation_overlay']['requirements']=={f'ILC-{i:02}':'LOCAL_PASS_RECORDED_SCOPED' for i in range(4,26)},'overlay')
    require(m['independent_approval'] is False and m['open_targets']==['GAP-07','GAP-12','PO-10','PO-11'],'scope targets')
    print('AFR integrity PASS; ILC Fix1 bound; GAP-07 GAP-12 PO-10 PO-11 OPEN')
if __name__=='__main__': run()
