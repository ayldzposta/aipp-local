"""Review-only integrity gate. Never grants normative approval."""
import hashlib, json, pathlib, sys, zipfile
ROOT = pathlib.Path(__file__).resolve().parents[1]

def require(ok, message):
    if not ok: raise ValueError(message)

def validate(r, old, manifest, atomic):
    require(r['version']=='0.1.29-rc.7.2.5.57', 'version')
    require(r['complete'] is False and r['review_only'] is True and r['independent_approval'] is False and r['normative_promotion']==0, 'unsafe promotion')
    require(r['decision']=='ECF OPEN — REMEDIATION REQUIRED' and r['production_correspondence']=='OPEN' and r['cross_model_composition']=='NOT PROVEN', 'closure')
    require(r['theorems']==manifest['theorems'] and len(r['theorems'])==54, 'theorem inventory')
    for key in ('gaps','proof_obligations'):
        require(len(r[key])==len(old[key])==12, 'missing assessment')
        for a,b in zip(r[key],old[key]):
            require(all(a.get(k)==v for k,v in b.items()), 'baseline drift')
            require(bool(a.get('model')), 'missing model mapping')
            if key=='gaps': require(bool(a.get('formal_gain')) and bool(a.get('limitation')), 'missing scope')
            else: require(a.get('production_closed') is False and bool(a.get('formal_scope')), 'proof promotion')
    require(r['counts']==atomic['counts']==old['counts'], 'atomic counts')
    require(r['blockers']==atomic['blockers'] and any(x['id']=='ECF' and x['evaluated_status']=='OPEN' for x in r['blockers']), 'blocker drift')
    require(r['requirements']=={k:atomic['criteria_details'][k] for k in ('FR-035-A','FR-035-B')}, 'requirement drift')
    require(all(not x['evidence_ready'] and not x['review_approved'] for x in r['requirements'].values()), 'requirement promotion')

def run(root=ROOT):
    load=lambda f: json.loads(f.read_text())
    r=load(root/'conformance/ECR4_2972557.json'); old=load(root/'docs/ECR3_2972549.json'); m=load(root/'formal/ifa-manifest.json')
    base=root/'evidence-v0.1.29.7.2.5.56-uploaded/evidence.zip'
    with zipfile.ZipFile(base) as z:
        raw=z.read('aiplus-evidence-2972556/REQUIREMENT_STATUS.json'); atomic=json.loads(raw)
    validate(r,old,m,atomic)
    require(r['baseline_replay']=={'exit_code':2,'byte_identical':True,'sha256':hashlib.sha256(raw).hexdigest()}, 'baseline replay record')
    actual={str(f.relative_to(root)):f for f in root.glob('evidence-*-uploaded/evidence.zip')}
    expected={a['path']:a['sha256'] for a in r['archives']}
    if (root/'conformance/PCR_2972558.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.57-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='8e2231ee4ec48f0fd0e98d6133622e30c214fbf52bfad53c5ffc2a7a6dc69a58','PCR baseline hash')
        with zipfile.ZipFile(new) as z: require(z.testzip() is None,'PCR baseline CRC')
    if (root/'conformance/LCC_2972559.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.58-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='025c2a186139b2758d357a5d26016f6caf147eef630ace95178e535a6644b2f3','LCC baseline hash')
        with zipfile.ZipFile(new) as z: require(z.testzip() is None,'LCC baseline CRC')
    if (root/'conformance/PRC_2972560.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.59-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='7aa49c0554ddcfc8ec91358b588816d256adc7372d7785967eab706b5c89e74b','PRC baseline hash')
        with zipfile.ZipFile(new) as z: require(z.testzip() is None,'PRC baseline CRC')
        acceptance=load(root/'conformance/LCC_ACCEPTANCE_2972559.json')
        require(acceptance['finding']=='LCC-AUDIT-001' and acceptance['version']=='0.1.29-rc.7.2.5.59' and acceptance['evidence_archive_sha256']==hashlib.sha256(new.read_bytes()).hexdigest(),'LCC acceptance binding')
        with zipfile.ZipFile(new) as z:
            prefix='aiplus-evidence-2972559/'
            require(acceptance['evidence_files_sha256']=={n[len(prefix):]:hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist() if not n.endswith('/')},'LCC acceptance evidence inventory')

    if (root/'conformance/TRC_2972561.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.60-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='2d4c0c454b16bf45d5ec62f125886ba73ac9ae9c139cf2eb689e39250751a82d','TRC baseline hash')
        acceptance=load(root/'conformance/PRC_ACCEPTANCE_2972560.json')
        require(acceptance['finding']=='PRC-AUDIT-001' and acceptance['version']=='0.1.29-rc.7.2.5.60' and acceptance['evidence_archive_sha256']==hashlib.sha256(new.read_bytes()).hexdigest(),'PRC acceptance binding')
        require(acceptance['production_approval']=='BLOCKED' and acceptance['baseline']=='ACCEPTED_SCOPED','PRC acceptance scope')
        with zipfile.ZipFile(new) as z:
            require(z.testzip() is None,'TRC baseline CRC')
            prefix='aiplus-evidence-2972560/'
            require(acceptance['evidence_files_sha256']=={n[len(prefix):]:hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist() if not n.endswith('/')},'PRC acceptance evidence inventory')
    if (root/'conformance/ARC_2972562.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.61-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='22f4b56c9d1d9a26224fa499372af992a93a326e97e12aba8ce56c764e18c3ab','ARC baseline hash')
        acceptance=load(root/'conformance/TRC_ACCEPTANCE_2972561.json')
        require(acceptance['finding']=='TRC-AUDIT-001' and acceptance['version']=='0.1.29-rc.7.2.5.61' and acceptance['evidence_archive_sha256']==hashlib.sha256(new.read_bytes()).hexdigest(),'TRC acceptance binding')
        require(acceptance['production_approval']=='BLOCKED' and acceptance['baseline']=='ACCEPTED_SCOPED','TRC acceptance scope')
        with zipfile.ZipFile(new) as z:
            require(z.testzip() is None,'ARC baseline CRC')
            prefix='aiplus-evidence-2972561/'
            require(acceptance['evidence_files_sha256']=={n[len(prefix):]:hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist() if not n.endswith('/')},'TRC acceptance evidence inventory')
    if (root/'conformance/CFA_2972563.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.62-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='6b702c56b3d47f681da96a5e3a4586d9e6a080efe8f6d2f120d68a34462aaf36','ARC baseline hash')
        acceptance=load(root/'conformance/ARC_ACCEPTANCE_2972562.json')
        require(acceptance['finding']=='ARC-AUDIT-001' and acceptance['version']=='0.1.29-rc.7.2.5.62' and acceptance['evidence_archive_sha256']==hashlib.sha256(new.read_bytes()).hexdigest(),'ARC acceptance binding')
        require(acceptance['production_approval']=='BLOCKED' and acceptance['baseline']=='ACCEPTED_SCOPED','ARC acceptance scope')
        with zipfile.ZipFile(new) as z:
            require(z.testzip() is None,'ARC baseline CRC')
            prefix='aiplus-evidence-2972562/'
            require(acceptance['evidence_files_sha256']=={n[len(prefix):]:hashlib.sha256(z.read(n)).hexdigest() for n in z.namelist() if not n.endswith('/')},'ARC acceptance evidence inventory')
    if (root/'conformance/ECR5_2972564.json').is_file():
        new=actual.pop('evidence-v0.1.29.7.2.5.63-uploaded/evidence.zip')
        require(hashlib.sha256(new.read_bytes()).hexdigest()=='2483403bdd84200cd34fc337d14fdc599fa58c3c10458822b9bab312868af8ff', 'CFA baseline hash')
    if (root/'conformance/CTR_2972565.json').is_file():
        actual.pop('evidence-v0.1.29.7.2.5.64-uploaded/evidence.zip')
    require(len(expected)==len(r['archives']) and set(actual)==set(expected), 'archive inventory')
    for name,f in actual.items():
        require(hashlib.sha256(f.read_bytes()).hexdigest()==expected[name], 'archive hash '+name)
        with zipfile.ZipFile(f) as z: require(z.testzip() is None, 'archive CRC '+name)
    for a in old['archives']: require(expected.get(a['path'])==a['sha256'], 'historical hash drift')
    print('ECR4 review integrity PASS; archives=%d; gaps closed=0/12; ECF OPEN' % len(actual))
    return r

if __name__=='__main__': run()
