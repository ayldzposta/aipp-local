import json,zipfile,re
from pathlib import Path
import ecr6_assessment as e
import tcr_assessment
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"formal"))
import tcr_audit
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
def run(root=ROOT):
    tcr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    a=load('TCR_ACCEPTANCE_2972575.json'); m=load('PLR_2972576.json'); require=e.require
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']==m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and a['gaps_closed']==m['gaps_closed']==a['normative_promotion']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'PLR-{i:02}' for i in range(1,25)] and all(x['status']=='OPEN' for x in m['requirements'][-3:]),'requirements')
    p=root/'audit-history/aiplus-evidence-2972575.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='2389062ab0f409cdca86ae948e7b88ec342f48be43e488d24f1c0796e9ca52f6','archive')
    require(a['source_archive_sha256']=='25cf9cf1b4d9e28d916073c5ccbf9cf7007c20186199dddb472430780cbe3e90','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==105,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==512,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode())
            require(len(rows)==102 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==702,'mode '+mode)
        e.formal_inventory(z,root)
        for stage,count in [('cpr',5),('uro',6),('ilc',9),('afr',8),('tcr',9)]:
            require(z.read(stage+'-manifest.json')==(root/'formal'/(stage+'-manifest.json')).read_bytes(),'manifest '+stage)
            lines=z.read(stage+'-lean.log').decode().splitlines()
            require(lines[-1]==stage.upper()+' strict audit: '+str(count)+' exact theorem names and axiom sets PASS','audit '+stage)
            require(len(lines)==count+2 and all('does not depend on any axioms' in x for x in lines[1:-1]),'axioms '+stage)
        tcr_audit.audit('\n'.join(z.read('tcr-lean.log').decode().splitlines()[:-1]))
        require((a['formal'],a['axiom_free'])==(125,86),'formal totals')
        require(z.read('tcr-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for n,c in [('conformance-tests.log',89),('formal-tests.log',30)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
    require(m['independent_approval'] is False and m['open_targets']==['PO-12'],'scope targets')
    print('PLR integrity PASS; TCR bound; PO-12 OPEN')
if __name__=='__main__': run()
