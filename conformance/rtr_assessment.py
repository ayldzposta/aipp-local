"""Replay ECR7 baseline without promoting production claims."""
import json,re,zipfile
from pathlib import Path
from collections import Counter
import ecfr_assessment
import mio_assessment
import prb_assessment
import ecr7_assessment
import ecr6_assessment as e
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
require=e.require
STAGES={'ifa':54,'cfa':8,'ctr':5,'ira':4,'hac':4,'elc':7,'flp':6,'cpr':5,'uro':6,'ilc':9,'afr':8,'tcr':9,'plr':10}
def scope(m):
    require(m['version']=='0.1.29-rc.7.2.5.81' and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['independent_approval'] is False and m['gaps_closed']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'RTR-{i:02}' for i in range(1,37)],'ids')
    require([x['status'] for x in m['requirements']]==['IMPLEMENTED' if i<=2 else 'OPEN' if i in {34, 35, 36, 8, 9, 11, 12, 13, 15, 16, 17, 18, 20, 24} else 'LOCAL_PENDING' for i in range(1,37)],'status')
def run(root=ROOT):
    ecfr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    m=load('ECR7_2972577.json'); a=load('ECFR_FIX1_ACCEPTANCE_2972580.json'); scope(load('RTR_2972581.json'))
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED' and a['gaps_closed']==a['normative_promotion']==0 and (a['formal'],a['axiom_free'])==(171,132),'acceptance')
    p=root/'audit-history/aiplus-evidence-2972580-Fix1.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='7fbaa11f4e812105f24a553843776efa4975bbbb515b9636dcbcd1fc55e88b82','archive')
    require(a['source_archive_sha256']=='a3cf7bcfd0898a5f560764609d0f7d741ad634af0c1a420ce0e81230fdad217e','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==132,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==566,'source inventory')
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
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode()); require(len(rows)==106 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==754,'mode '+mode)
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
        for n,c in [('conformance-tests.log',94),('formal-tests.log',38)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
        for n,end in [('preflight','ECFR_PREFLIGHT=PASS'),('rust-verification','RUST_EXIT_CODE=0'),('lean-verification','LEAN_EXIT_CODE=0'),('full-verification','VERIFY_EXIT_CODE=0')]: require(z.read('ecfr-fix1-'+n+'.log').decode().splitlines()[-1]==end,'exit '+n)
    print('RTR integrity PASS; ECFR Fix1 bound; ECF OPEN')
if __name__=='__main__': run()
