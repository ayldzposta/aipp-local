"""Validate historical acceptance and reject unsupported closure claims."""
import hashlib,json,pathlib,zipfile,re
import ecr5_assessment
ROOT=pathlib.Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
def require(ok,msg):
    if not ok: raise ValueError(msg)
def run(root=ROOT):
    old=ecr5_assessment.run(root)
    load=lambda n:json.loads((root/n).read_text())
    a=load('conformance/ECR5_ACCEPTANCE_2972564.json'); r=load('conformance/CTR_2972565.json')
    p=root/'evidence-v0.1.29.7.2.5.64-uploaded/evidence.zip'
    require(a['finding']=='ECR5-AUDIT-001' and a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED' and a['independent_approval'] is False,'acceptance scope')
    require(H(p.read_bytes())==a['evidence_archive_sha256'],'archive hash')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None,'CRC'); prefix='aiplus-evidence-2972564/'
        read=lambda n:z.read(prefix+n)
        require(a['evidence_files_sha256']=={n[len(prefix):]:H(z.read(n)) for n in z.namelist() if not n.endswith('/')},'file inventory')
        report=json.loads(read('gate/report.json')); atomic=json.loads(read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==report['source_sha256'] and len(a['source_sha256'])==374,'source binding')
        changed={'Cargo.toml','Cargo.lock','conformance/source_inventory.py','conformance/ecr4_assessment.py','conformance/ecr5_assessment.py'}
        for n,h in a['source_sha256'].items():
            if n not in changed: require(H((root/n).read_bytes())==h,'source drift '+n)
        require(len(report['results'])==298 and all(x['status']=='PASS' for x in report['results']),'functional')
        require(atomic['exit_code']==a['atomic_exit']==2,'atomic')
        for mode in ('default','arena','reserve','all_dead','combined'):
            rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',read('msrv-'+mode+'.txt').decode())
            require(rows and all(b==c=='0' for _,b,c in rows) and sum(int(x[0]) for x in rows)==a['rust_counts'][mode]==622,'Rust evidence')
        require(read('ecr5-lean-verification.log')==read('cfa-lean.log')+b'LEAN_EXIT_CODE=0\n','Lean log')
    require(r['version']=='0.1.29-rc.7.2.5.65' and r['production_correspondence']=='OPEN' and r['production_approval']=='BLOCKED' and r['normative_promotion']==r['gaps_closed']==0,'unsafe closure')
    require([x['id'] for x in r['requirements']]==[f'CTR-{i:02}' for i in range(1,19)],'CTR inventory')
    require(r['formal_execution']=='PENDING_KERNEL' and r['rust_execution']=='PENDING_LOCAL','unverified execution promotion')
    print('CTR integrity PASS; ECR5 acceptance bound; GAP-11 PO-01 PO-02 OPEN')
if __name__=='__main__': run()
