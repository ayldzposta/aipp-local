"""Replay scoped historical evidence; never promote production requirements."""
import hashlib,json,re,zipfile
from pathlib import Path
import flp_assessment,ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
MODES=('default','arena','reserve','all_dead','combined')
def require(ok,msg):
    if not ok: raise ValueError(msg)
def scope(m,old):
    require(m['version']=='0.1.29-rc.7.2.5.70' and m['review_only'] is True and m['complete'] is False and m['independent_approval'] is False and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['gaps_closed']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'ECR6-{i:02}' for i in range(1,23)],'review inventory')
    require([x['status'] for x in m['requirements']]==['LOCAL_PENDING' if i in (18,19) else 'REVIEW_IMPLEMENTED' for i in range(1,23)],'review status')
    for key in ('gaps','proof_obligations'):
        require([{k:v for k,v in x.items() if k!='ecr6_gain'} for x in m[key]]==old[key] and all(x.get('ecr6_gain') for x in m[key]),'historical scope '+key)
    require(m['fr035']==old['requirements'] and m['blockers']==old['blockers'] and m['counts']==old['counts'],'atomic scope')
    require((m['formal'],m['axiom_free'])==(88,49),'formal totals')
def formal_inventory(z,root):
    all_names={}
    for stage,count,free in [('ifa',54,24),('cfa',8,1),('ctr',5,4),('ira',4,4),('hac',4,3),('elc',7,7),('flp',6,6)]:
        name=stage+'-manifest.json'; raw=z.read(name); require(raw==(root/'formal'/name).read_bytes(),'manifest '+stage)
        manifest=json.loads(raw); expected=manifest.get('exact_axioms',manifest['theorems']); lines=z.read(stage+'-lean.log').decode().splitlines()
        require(bool(re.fullmatch(r'Lean \(version 4\.19\.0, [^,]+, commit 6caaee842e94, Release\)',lines[0])),'Lean version '+stage)
        observed={}; nrows=0
        for line in lines[1:]:
            match=re.fullmatch(r"'([^']+)' (does not depend on any axioms|depends on axioms: \[(.*)\])",line)
            if match:
                nrows+=1; observed[match[1]]=sorted(match[3].split(', ')) if match[3] else []
        require(nrows==len(observed)==count and observed==expected and sum(not a for a in observed.values())==free,'axioms '+stage)
        require(not set(all_names)&set(observed),'duplicate theorem'); all_names.update(observed)
    require(len(all_names)==88 and sum(not a for a in all_names.values())==49,'formal inventory')
    return all_names
def mode_count(raw):
    rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',raw.decode())
    require(len(rows)==97 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==656,'mode results')
def run(root=ROOT):
    flp_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    m=load('ECR6_2972570.json'); scope(m,load('ECR5_2972564.json')); a=load('FLP_ACCEPTANCE_2972569.json')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED' and a['gaps_closed']==a['normative_promotion']==0 and (a['formal'],a['axiom_free'])==(88,49),'acceptance')
    require(a['source_archive_sha256']=='2ee6919e98eb80c4226c65744f22ef3820edd82ba19731810bc80f258b10aa0e','source archive binding')
    p=root/'audit-history/aiplus-evidence-2972569.zip'; require(H(p.read_bytes())==a['evidence_archive_sha256']=='a605b4f6a52de608639ec43e47266177d1e9f41cd6e2baba4cb9136a946141de','archive binding')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist()))==71,'ZIP inventory')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(a['source_sha256'])==446,'source inventory')
        for n,h in a['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((root/n).read_bytes())==h,'source drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'] and at['blockers']==m['blockers'],'atomic binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
        require(set(at['provenance']['msrv_and_freeze_sha256'])=={'msrv-'+x+'.txt' for x in MODES}|{'freeze.txt'},'mode inventory')
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(H(z.read(n))==h,'mode hash')
        for mode in MODES: mode_count(z.read('msrv-'+mode+'.txt'))
        require(z.read('flp-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
        for name,n in [('conformance-tests.log',81),('formal-tests.log',20)]: require(re.search(r'Ran '+str(n)+r' tests? in ',z.read(name).decode()) and re.search(r'^OK$',z.read(name).decode(),re.M),'Python '+name)
        formal_inventory(z,root)
        for x in at['results']:
            if x['id'] in ('FR-035-A','FR-035-B'): require(x['status']=='PARTIAL','FR035')
        require({x['id'] for x in at['results'] if x['id'] in ('FR-035-A','FR-035-B')}=={'FR-035-A','FR-035-B'},'FR035 inventory')
    print('ECR6 integrity PASS; FLP bound; 88 theorem / 49 axiom-free; gaps closed=0/12; ECF OPEN; production BLOCKED')
if __name__=='__main__': run()
