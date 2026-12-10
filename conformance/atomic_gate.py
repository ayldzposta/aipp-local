"""Fail-closed evidence inventory; candidate links never grant normative PASS."""
from source_inventory import validate_source_hashes, release_version
from approval import Reviews, digest, criterion, aggregate, release
import argparse, collections, csv, hashlib, json, pathlib, re
P=pathlib.Path(__file__).resolve().parents[1]; C=P/'conformance'
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def load(p): return json.loads(p.read_text())
def unique(rows):
    d={x['id']:x for x in rows}
    if len(d)!=len(rows): raise ValueError('duplicate IDs')
    return d
def require(ok,msg):
    if not ok: raise ValueError(msg)
def inventory():
    idx=unique(load(C/'EVIDENCE_INDEX.json')); 
    with (C/'baseline/ATOMIC_RTM.csv').open() as f: base=unique(list(csv.DictReader(f)))
    api={x['requirement'] for x in load(C/'baseline/fixtures.json') if x['release']=='R1' and x['requirement'].startswith('LIB-')}
    require(set(idx)==set(base)|api|{'NFR-018-R1-A','NFR-018-R1-B'},'inventory coverage mismatch')
    for k,x in base.items():
        require(all(idx[k][f]==x[f] for f in ('parent','kind','source','requirement','release','design','test')),'baseline drift '+k)
    return idx
def coverage_complete(policy, refs, observed):
    groups=policy['groups']; required=policy['required']
    require(set(groups)=={'positive','negative','boundary'} and set(required)<=set(groups) and bool(required),'coverage policy incomplete')
    applicability=policy.get('applicability')
    if applicability is None: require(set(required)==set(groups),'missing applicability')
    else:
        require(set(applicability)==set(groups),'missing applicability')
        require(all(a['status'] in ('REQUIRED','NOT APPLICABLE') and bool(a['reason'].strip()) for a in applicability.values()),'invalid applicability')
        require(set(required)=={g for g,a in applicability.items() if a['status']=='REQUIRED'},'required category mismatch')
        require(all(not groups[g] for g in groups if g not in required),'excluded category has cases')
    require(all(len(v)==len(set(v)) and set(v)<=set(refs) for v in groups.values()),'invalid coverage links')
    require(set(groups['positive']).isdisjoint(groups['negative']),'contradictory polarity')
    return all(groups[k] and all(observed.get(ref)=='PASS' for ref in groups[k]) for k in required)

def msrv_evidence(folder):
    result={}
    for mode in ('default','arena','reserve','all_dead','combined'):
        f=folder.parent/('msrv-'+mode+'.txt')
        require(f.is_file(),'missing MSRV log '+mode)
        txt=f.read_text(); matches=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',txt)
        require(matches and sum(int(x[1]) for x in matches)>=572 and all(x[0]=='ok' and x[2]=='0' and x[3]=='0' for x in matches),'invalid MSRV result '+mode)
        result[f.name]=sha(f)
    f=folder.parent/'freeze.txt';require(f.is_file() and f.read_text().strip()=='GC freeze and feature isolation: PASS','missing freeze evidence');result[f.name]=sha(f)
    return result

def blocker_ready(policy, statuses):
    return policy['complete'] is True and bool(policy['requirements']) and all(statuses.get(k)=='PASS' for k in policy['requirements'])

def evaluate(folder=None, registry=None, pin=None, approvals=None):
    idx=inventory(); observed={}; source={}; provenance={}; valid=False
    if folder:
        rp=folder/'report.json'; sp=folder/'source-results.json'; r=load(rp); s=load(sp)
        require(r['version']==release_version(P),'stale version')
        validate_source_hashes(P,r['source_sha256'])
        require(bool(re.fullmatch('[0-9a-f]{64}',r.get('binary_sha256') or '')) and r['binary_sha256']==s['binary_sha256'] and r['platform']==s['platform'],'binary/platform mismatch')
        observed=unique(r['results']); source=unique(s['results']); manifest=unique(load(C/'source_manifest.json'))
        require(set(source)==set(manifest),'source fixture coverage mismatch')
        require(observed.get('source_acceptance',{}).get('status') in ('PASS','FAIL'),'source runner unavailable')
        for k,x in source.items():
            m=manifest[k]; require(all(x.get(f)==m.get(f) for f in ('requirement','path','expected','diagnostic')),'fixture mismatch '+k)
            codes=re.findall(r'\b(?:LEX|PAR|SEM)\d{3}\b',x.get('stderr',''))
            ok=(x.get('exit')==0 and x.get('stdout')=='semantic OK\n' and not x.get('stderr')) if m['expected']=='accept' else (x.get('exit')==1 and not x.get('stdout') and codes==[m['diagnostic']])
            require(x['status']==('PASS' if ok else 'FAIL'),'source oracle mismatch '+k)
        for d in load(C/'differential.json'):
            for mode in ('run','run-mir'):
                k=d['id']+':'+mode; x=observed[k]; codes=re.findall(r'\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b',x.get('stderr',''))
                ok=x.get('exit')==d['exit'] and x.get('stdout')==d['stdout'] and codes==([d['diagnostic']] if d['diagnostic'] else []) and (d['diagnostic'] or not x.get('stderr'))
                if 'exit' in x:
                    require(x['status']==('PASS' if ok else 'FAIL') or (ok and x['status']=='FAIL' and x.get('error')=='diagnostic source span/message mismatch'),'differential oracle mismatch '+k)
                else: require(x['status']=='BLOCKED','missing execution result '+k)
        provenance={'report_sha256':sha(rp),'source_results_sha256':sha(sp),'binary_sha256':r['binary_sha256'],'platform':r['platform'],'version':r['version'],'msrv_and_freeze_sha256':msrv_evidence(folder),'trust':'local unsigned report; binary not independently replayed'};valid=True
    criteria=unique(load(C/'ACCEPTANCE_CRITERIA.json'))
    mapping=unique(load(C/'CRITERION_LINKS.json'))
    required={k for k,x in idx.items() if x['scope']=='R1_CANDIDATE'}
    require(set(criteria)==required|{f'NUM-001-0{i}' for i in range(1,5)}|{'CON-001-01','CON-001-02'},'criteria inventory mismatch')
    require(set(mapping)==set(criteria),'criterion mapping mismatch')
    decisions=load(C/'SCOPE_DECISIONS.json')
    blockers=load(C/'R1_BLOCKERS.json')
    if folder and (folder.parent/'mic2951.json').is_file():
        provenance['mic2951_sha256']=sha(folder.parent/'mic2951.json')
    from fac296 import history
    provenance['historical_performance']=history(P)
    binding=digest({'provenance':provenance,'criteria':criteria,'mapping':mapping,'inventory':idx,'scope':decisions,'blockers':blockers,'manifest':r['source_sha256'] if valid else {}})
    reviews=Reviews(registry,pin,approvals,binding)
    policies=unique(load(C/'COVERAGE_POLICY.json')); require(set(policies)==set(criteria),'coverage inventory mismatch')
    bp=unique(load(C/'BLOCKER_EVIDENCE.json')); require(set(bp)=={b['id'] for b in blockers},'blocker inventory mismatch')
    states={}; details={}
    for k,m in mapping.items():
        refs=m['cases']; require(len(set(refs))==len(refs),'duplicate criterion case')
        vals=[]; polarity={}
        for ref in refs:
            kind,case=ref.split(':',1)
            require(kind in ('source','differential','runtime','crs'),'unknown evidence kind')
            known=unique(load(C/'CRS_CASES.json')) if kind=='crs' else unique(load(C/'RUNTIME_CASES.json')) if kind=='runtime' else unique(load(C/'source_manifest.json')) if kind=='source' else {d['id']+':'+mode: d for d in load(C/'differential.json') for mode in ('run','run-mir')}
            require(case in known,'unknown evidence case '+case)
            oracle=known[case]; polarity[ref]='negative' if oracle.get('expected')=='reject' or oracle.get('exit')==1 else 'positive'
            if kind=='crs':
                require(oracle['criterion']==k,'CRS criterion mismatch')
                polarity[ref]=oracle['polarity']
                row=observed.get('crs:'+case,{})
                if row.get('status')=='PASS': require(row.get('exit')==0 and row.get('stdout')=='CRS OK '+case+'\n','CRS oracle mismatch')
                vals.append(row.get('status','NOT RUN'))
            elif kind=='runtime':
                polarity[ref]=oracle.get('polarity','positive')
                require(not oracle.get('supplementary'),'supplementary evidence cannot grant criterion readiness')
                require(oracle['criterion']==k,'runtime criterion mismatch')
                row=observed.get('runtime:'+case,{})
                if row.get('status')=='PASS':
                    require(row.get('exit')==0 and ('test '+oracle['test']+' ... ok') in row.get('stdout','') and '1 passed; 0 failed; 0 ignored' in row.get('stdout',''),'runtime oracle mismatch')
                vals.append(row.get('status','NOT RUN'))
            else: vals.append((source if kind=='source' else observed).get(case,{}).get('status','NOT RUN'))
        approved=valid and reviews.has('criterion:'+k,['TECHNICAL','QA','SECURITY'])
        require(all(polarity.get(ref)==group for group in ('positive','negative') for ref in policies[k]['groups'][group]),'coverage polarity mismatch '+k)
        ready=coverage_complete(policies[k],refs,dict(zip(refs,vals))) and bool(vals) and all(v=='PASS' for v in vals)
        states[k]=criterion(vals,approved and (ready or 'FAIL' in vals))
        details[k]={'evidence_ready':ready,'readiness_status':'EVIDENCE READY' if ready else 'INCOMPLETE','applicability_review_pending':not approved,'review_approved':approved,'test_results':dict(zip(refs,vals))}
    result=[]
    for k,x in idx.items():
        refs=[('source',i,source.get(i)) for i in x['source_cases']]+[('differential',i+':'+m,observed.get(i+':'+m)) for i in x['differential_cases'] for m in ('run','run-mir')]
        evidence=[{'kind':t,'id':i,'status':v['status'] if v else 'NOT RUN'} for t,i,v in refs]
        status=x['status']
        if k in required:
            related=[k]
            if k.startswith('FR-032'): related += [f'NUM-001-0{i}' for i in range(1,5)]
            if k.startswith('NFR-018-R1'): related += ['CON-001-01','CON-001-02']
            status=aggregate([states[i] for i in related])
            scope_target='RC-01' if k.startswith('FR-032') else 'SCOPE-CON' if k.startswith('NFR-018-R1') else None
            if scope_target and not reviews.has('scope:'+scope_target,['TECHNICAL','QA','SECURITY']):
                if status not in ('FAIL','FAILED EVIDENCE') and (k.startswith('FR-032') or status=='PASS'): status='BLOCKED'
        elif x['scope']=='CROSS_PROFILE_REVIEW':
            status='PASS' if valid and reviews.has('design:'+k,['TECHNICAL','QA','SECURITY']) else 'BLOCKED'
        result.append({'id':k,'scope':x['scope'],'status':status,'evidence':evidence})
    closed=[]
    for b in blockers:
        ok=valid and blocker_ready(bp[b['id']],{x['id']:x['status'] for x in result}) and reviews.has('blocker:'+b['id'],['TECHNICAL','QA','SECURITY'])
        if b['id'] in ('RC-01','SCOPE-CON'): ok=ok and reviews.has('scope:'+b['id'],['TECHNICAL','QA','SECURITY'])
        closed.append(ok); b['evaluated_status']='CLOSED' if ok else 'OPEN'
    functional_ok=valid and bool(observed) and all(x['status']=='PASS' for x in observed.values())
    mandatory=[x['status'] for x in result if x['scope'] in ('R1_CANDIDATE','CROSS_PROFILE_REVIEW')]+list(states.values())
    gate,code=release(mandatory,closed,functional_ok and reviews.has('release:R1',['OWNER','TECHNICAL','QA','SECURITY','RELEASE']))
    return {'gate':gate,'exit_code':code,'binding':binding,'evidence_integrity_checked':valid,'provenance':provenance,'evidence_ready_count':sum(d['evidence_ready'] for d in details.values()),'criteria_status':states,'criteria_details':details,'decimal_reference_corpus':observed.get('frc_decimal_corpus',{}).get('status','NOT RUN'),'counts':dict(collections.Counter(x['status'] for x in result)),'results':result,'blockers':blockers}
if __name__=='__main__':
    a=argparse.ArgumentParser();a.add_argument('--evidence',type=pathlib.Path);a.add_argument('--out',type=pathlib.Path,required=True);a.add_argument('--registry',type=pathlib.Path);a.add_argument('--registry-pin');a.add_argument('--approvals',type=pathlib.Path);args=a.parse_args()
    try: r=evaluate(args.evidence,args.registry,args.registry_pin,args.approvals)
    except (ValueError,KeyError,TypeError,OSError,RuntimeError) as e: r={'gate':'INVALID EVIDENCE','exit_code':3,'error':str(e)}
    args.out.write_text(json.dumps(r,indent=2));print(r.get('counts',{}));print(r['gate']);raise SystemExit(r['exit_code'])
