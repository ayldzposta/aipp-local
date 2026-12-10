"""Replay ECR7 baseline without promoting production claims."""
import json,re,zipfile
from pathlib import Path
from collections import Counter
import plr_assessment
import ecr6_assessment as e
import ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
require=e.require
STAGES={'ifa':54,'cfa':8,'ctr':5,'ira':4,'hac':4,'elc':7,'flp':6,'cpr':5,'uro':6,'ilc':9,'afr':8,'tcr':9,'plr':10}
def scope(m,old):
    require(m['review_only'] is True and m['complete'] is False and m['independent_approval'] is False and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['gaps_closed']==m['normative_promotion']==0,'scope')
    require(m['version']=='0.1.29-rc.7.2.5.77' and (m['formal'],m['axiom_free'])==(135,96),'version/totals')
    for key in ('gaps','proof_obligations'):
        require([{k:v for k,v in x.items() if k!='ecr7_gain'} for x in m[key]]==old[key] and all(x['ecr7_gain'] for x in m[key]),key)
    for key in ('counts','blockers','fr035'): require(m[key]==old[key],key)
    require([x['id'] for x in m['requirements']]==[f'ECR7-{i:02}' for i in range(1,21)],'requirements')
    require([x['status'] for x in m['requirements']]==['PARTIAL' if i in (7,8,18) else 'REVIEW_IMPLEMENTED' for i in range(1,21)],'review status')
def formal_inventory(z,root):
    out={}
    for stage,count in STAGES.items():
        name=stage+'-manifest.json'; raw=z.read(name); require(raw==(root/'formal'/name).read_bytes(),'manifest '+stage)
        m=json.loads(raw); expected=m.get('exact_axioms',m['theorems']); lines=z.read(stage+'-lean.log').decode().splitlines()
        require(bool(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',lines[0])),'Lean version')
        rows=[re.fullmatch(r"'([^']+)' (does not depend on any axioms|depends on axioms: \[(.*)\])",l) for l in lines[1:]]
        rows=[x for x in rows if x]; observed={x[1]:sorted(x[3].split(', ')) if x[3] else [] for x in rows}
        require(len(rows)==len(observed)==count and observed==expected and not set(out)&set(observed),'axioms '+stage); out.update(observed)
    require(len(out)==135 and sum(not x for x in out.values())==96,'formal totals'); return out
def run(root=ROOT):
    plr_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    m=load('ECR7_2972577.json'); scope(m,load('ECR6_2972570.json')); a=load('PLR_FIX1_ACCEPTANCE_2972576.json')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED' and a['gaps_closed']==a['normative_promotion']==0 and (a['formal'],a['axiom_free'])==(135,96),'acceptance')
    p=root/'audit-history/aiplus-evidence-2972576-Fix1.zip'
    require(e.H(p.read_bytes())==a['evidence_archive_sha256']=='4aac6167e5d74918cddee1ffdc2bf872218f83c75f66e897e780217ba3e84c96','archive')
    require(a['source_archive_sha256']=='00b4bd27a0d5f204452cf1efaee5b5901501a86f422a299766ad46303e2bcb33','source archive')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==111,'ZIP')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:e.H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(r['source_sha256'])==524,'source inventory')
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
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode()); require(len(rows)==103 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==712,'mode '+mode)
        formal_inventory(z,root)
        for n,c in [('conformance-tests.log',90),('formal-tests.log',32)]: require(re.search(r'Ran '+str(c)+r' tests? in ',z.read(n).decode()) and re.search(r'^OK$',z.read(n).decode(),re.M),'Python '+n)
        for n,end in [('preflight','PLR_PREFLIGHT=PASS'),('rust-verification','RUST_EXIT_CODE=0'),('lean-verification','LEAN_EXIT_CODE=0'),('full-verification','VERIFY_EXIT_CODE=0')]: require(z.read('plr-fix1-'+n+'.log').decode().splitlines()[-1]==end,'exit '+n)
    print('ECR7 integrity PASS; PLR Fix1 bound; 135 theorem / 96 axiom-free; GAP/PO closed=0/12 each; ECF OPEN; production BLOCKED')
if __name__=='__main__': run()
