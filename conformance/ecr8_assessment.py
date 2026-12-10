import json,re,zipfile
from pathlib import Path
from collections import Counter
import rtr_assessment
import ecfr_assessment
import mio_assessment
import prb_assessment
import ecr7_assessment
import ecr6_assessment as e
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
require=e.require
STAGES={'ifa':54,'cfa':8,'ctr':5,'ira':4,'hac':4,'elc':7,'flp':6,'cpr':5,'uro':6,'ilc':9,'afr':8,'tcr':9,'plr':10}
def scope(m,old):
    require(m['version']=='0.1.29-rc.7.2.5.82' and m['review_only'] is True and m['complete'] is False and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['independent_approval'] is False and m['gaps_closed']==m['normative_promotion']==0 and (m['formal'],m['axiom_free'])==(187,148),'scope')
    for k in ('gaps','proof_obligations','counts','blockers','fr035'): require(m[k]==old[k],k)
    require([x['id'] for x in m['requirements']]==[f'ECR8-{i:02}' for i in range(1,25)],'ids')
    require([x['status'] for x in m['requirements']]==['PARTIAL' if i in (4,7,8,13,18,21,22,23) else 'REVIEW_IMPLEMENTED' for i in range(1,25)],'status')
def run(root=ROOT):
    rtr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    m=load('ECR8_2972582.json'); a=load('RTR_FIX1_ACCEPTANCE_2972581.json'); scope(m,load('ECR7_2972577.json'))
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED' and a['gaps_closed']==a['normative_promotion']==0 and (a['formal'],a['axiom_free'])==(187,148),'acceptance')
    p=root/'audit-history/aiplus-evidence-2972581.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='3a3f668196755e3d75263f4546648709fb3db527312c3009c0196f441215f538','archive')
    require(a['source_archive_sha256']=='ad2ba8aa1697455df56b4c4a6027e403e656d4ea31493521663b6515d254783f','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==138,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==578,'source inventory')
        for n,h in r['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(e.H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'] and at['blockers']==m['blockers'] and at['counts']==m['counts'],'atomic')
        require(len(at['results'])==len({x['id'] for x in at['results']})==450 and dict(Counter(x['status'] for x in at['results']))==at['counts'],'atomic rows')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(e.H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        require(set(at['provenance']['msrv_and_freeze_sha256'])=={'msrv-'+x+'.txt' for x in e.MODES}|{'freeze.txt'},'mode inventory')
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(e.H(z.read(n))==h,'mode hash')
        for mode in e.MODES:
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode()); require(len(rows)==107 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==772,'mode '+mode)
        ecr7_assessment.formal_inventory(z,root)
        import sys
        sys.path.insert(0,str(root/"formal"))
        import prb_audit
        require(z.read("prb-manifest.json")== (root/"formal/prb-manifest.json").read_bytes(),"PRB manifest")
        prb_audit.audit("\n".join(z.read("prb-lean.log").decode().splitlines()[:-1]))
        import mio_audit
        require(z.read("mio-manifest.json")== (root/"formal/mio-manifest.json").read_bytes(),"MIO manifest")
        mio_audit.audit("\n".join(z.read("mio-lean.log").decode().splitlines()[:-1]))
        import ecfr_audit
        require(z.read("ecfr-manifest.json")== (root/"formal/ecfr-manifest.json").read_bytes(),"ECFR manifest")
        ecfr_audit.audit("\n".join(z.read("ecfr-lean.log").decode().splitlines()[:-1]))
        import rtr_audit
        require(z.read('rtr-manifest.json')==(root/'formal/rtr-manifest.json').read_bytes(),'RTR manifest')
        rtr_audit.sources()
        rtr_audit.audit("\n".join(z.read('rtr-lean.log').decode().splitlines()[:-1]))
        require(a['reconciliation']=={n:r['source_sha256'][n] for n in ('formal/RTR.lean','formal/rtr-manifest.json')},'reconciliation')
        require(len(r['supplementary_atomic_evidence'])==56,'supplementary')
        for n,c in [('conformance-tests.log',95),('formal-tests.log',40)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
        for n,end in [('preflight','RTR_PREFLIGHT=PASS'),('rust-verification','RUST_EXIT_CODE=0'),('lean-verification','LEAN_EXIT_CODE=0'),('full-verification','VERIFY_EXIT_CODE=0')]: require(z.read('rtr-'+n+'.log').decode().splitlines()[-1]==end,'exit '+n)
    print('ECR8 integrity PASS; RTR Fix1 bound; 187 theorem / 148 axiom-free; production BLOCKED')
if __name__=='__main__': run()
