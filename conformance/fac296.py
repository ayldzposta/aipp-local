"""Historical evidence binding only: never promote retrospective results."""
import hashlib,json

def history(root):
    manifest=json.loads((root/'conformance/FAC_HISTORY.json').read_text())
    expected={'docs/historical-2951/'+n for n in ('mic2951.json','REQUIREMENT_STATUS.json','sec2952-replay.json')}
    if set(manifest)!=expected: raise ValueError('historical inventory mismatch')
    for name,sha in manifest.items():
        if hashlib.sha256((root/name).read_bytes()).hexdigest()!=sha: raise ValueError('historical evidence mismatch '+name)
    r=json.loads((root/'docs/historical-2951/sec2952-replay.json').read_text())
    if r['input_sha256']!=manifest['docs/historical-2951/mic2951.json'] or r['normative_pass'] is not False or r['performance_blocker']!='OPEN': raise ValueError('historical replay binding mismatch')
    return {'sha256':manifest,'observations':r['observations'],'candidate_pass':sum(x['status']=='CANDIDATE PASS' for x in r['workloads'].values()),'normative_pass':False,'blocker':'OPEN','trust':'historical retrospective, not current execution'}
