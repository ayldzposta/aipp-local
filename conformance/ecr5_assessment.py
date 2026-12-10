"""Review-only evidence validation; no production approval authority."""
import hashlib,json,pathlib,zipfile,re,subprocess,sys,tempfile
import ecr4_assessment
ROOT=pathlib.Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
def require(ok,msg):
    if not ok: raise ValueError(msg)
def validate(r,old,atomic):
    require(r['version']=='0.1.29-rc.7.2.5.64','version')
    require(r['review_only'] is True and r['complete'] is False and r['independent_approval'] is False and r['normative_promotion']==0,'unsafe promotion')
    require(r['production_correspondence']=='OPEN' and r['decision']=='ECF OPEN — REMEDIATION REQUIRED','closure')
    for key in ('gaps','proof_obligations'):
        require(len(r[key])==len(old[key])==12,'inventory')
        for a,b in zip(r[key],old[key]):
            require(all(a.get(k)==v for k,v in b.items()),'historical scope drift')
            require(all(a.get(k) for k in ('ecr5_stage','ecr5_gain','ecr5_remaining')),'missing reassessment')
    require(r['counts']==atomic['counts'] and r['blockers']==atomic['blockers'],'atomic drift')
    require(r['requirements']=={k:atomic['criteria_details'][k] for k in ('FR-035-A','FR-035-B')},'criteria drift')
    require(all(not x['evidence_ready'] and not x['review_approved'] for x in r['requirements'].values()),'criteria promotion')
    require([x['id'] for x in r['ecr5_requirements']]==[f'ECR5-{i:02}' for i in range(1,19)],'review inventory')
    require(r['ecr5_requirements'][15]['status']=='OPEN' and r['ecr5_requirements'][16]['status']=='LOCAL_PENDING','approval/replay promotion')
def run(root=ROOT):
    load=lambda n:json.loads((root/n).read_text())
    old=ecr4_assessment.run(root); r=load('conformance/ECR5_2972564.json'); a=load('conformance/CFA_ACCEPTANCE_2972563.json')
    actual={str(p.relative_to(root)):H(p.read_bytes()) for p in root.glob('evidence-*-uploaded/evidence.zip')}
    if (root/'conformance/CTR_2972565.json').is_file():
        actual.pop('evidence-v0.1.29.7.2.5.64-uploaded/evidence.zip')
    require(len(r['archives'])==len(actual) and actual=={x['path']:x['sha256'] for x in r['archives']},'archive inventory')
    for n in actual:
        with zipfile.ZipFile(root/n) as z: require(z.testzip() is None,'CRC '+n)
    path='evidence-v0.1.29.7.2.5.63-uploaded/evidence.zip'; prefix='aiplus-evidence-2972563/'
    require(a['finding']=='CFA-AUDIT-001' and a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED' and a['evidence_archive_sha256']==actual[path],'acceptance scope')
    with zipfile.ZipFile(root/path) as z:
        read=lambda n:z.read(prefix+n)
        require(a['evidence_files_sha256']=={n[len(prefix):]:H(z.read(n)) for n in z.namelist() if not n.endswith('/')},'evidence files')
        report=json.loads(read('gate/report.json')); atomic=json.loads(read('REQUIREMENT_STATUS.json'))
        require(a['reconstructed_source_sha256']==report['source_sha256'] and len(report['source_sha256'])==368,'source binding')
        for n,h in report['source_sha256'].items():
            if n not in ('Cargo.toml','Cargo.lock','conformance/ecr4_assessment.py','conformance/source_inventory.py'):
                require(H((root/n).read_bytes())==h,'baseline drift '+n)
        require(len(report['results'])==298 and all(x['status']=='PASS' for x in report['results']),'functional results')
        for mode in ('default','arena','reserve','all_dead','combined'):
            rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',read('msrv-'+mode+'.txt').decode())
            require(rows and all(b==c=='0' for _,b,c in rows) and sum(int(x[0]) for x in rows)==a['rust_counts'][mode]==622,'Rust evidence')
        require(read('cfa-fix1-lean-verification.log')==read('cfa-lean.log')+b'LEAN_EXIT_CODE=0\n','Lean exit binding')
        require(read('cfa-manifest.json')==(root/'formal/cfa-manifest.json').read_bytes(),'CFA manifest')
        sys.path.insert(0,str(root/'formal'))
        import ifa_audit
        m=ifa_audit.manifest(); ifa_audit.sources(m)
        require(read('ifa-manifest.json')==(root/'formal/ifa-manifest.json').read_bytes(),'IFA manifest')
        ifa_audit.audit(read('ifa-lean.log').decode().rsplit('IFA audit:',1)[0],m)
        with tempfile.TemporaryDirectory() as t:
            p=pathlib.Path(t)/'cfa.log';p.write_bytes(read('cfa-lean.log').rsplit(b'CFA audit:',1)[0]);subprocess.run([sys.executable,str(root/'formal/cfa_audit.py'),'audit',str(p)],check=True)
    require(r['theorems']==list(load('formal/ifa-manifest.json')['theorems'])+load('formal/cfa-manifest.json')['theorems'] and len(set(r['theorems']))==62,'theorems')
    validate(r,old,atomic)
    print(f'ECR5 review integrity PASS; archives={len(actual)}; gaps closed=0/12; ECF OPEN')
    return r
if __name__=='__main__': run()
