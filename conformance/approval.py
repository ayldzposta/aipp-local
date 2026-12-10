"""Detached Ed25519 review attestations. Trust registry must be pinned out of band."""
import hashlib,json,pathlib,subprocess,tempfile,datetime,base64

def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()).hexdigest()

def canonical(obj):
    return json.dumps(obj,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()

class Reviews:
    def __init__(self, registry=None, pin=None, records=None, binding=None):
        self.binding=binding; self.approved={}
        if registry is None:
            if pin or records: raise ValueError('external trust registry required')
            return
        raw=registry.read_bytes()
        if hashlib.sha256(raw).hexdigest()!=pin: raise ValueError('trust registry pin mismatch')
        data=json.loads(raw); people={}; keys=set()
        for p in data['reviewers']:
            key=p['public_key']; der=subprocess.run(['openssl','pkey','-pubin','-outform','DER'],input=key.encode(),capture_output=True,timeout=10)
            if der.returncode or not der.stdout.startswith(bytes.fromhex('302a300506032b6570032100')) or len(der.stdout)!=44: raise ValueError('Ed25519 public key required')
            fingerprint=hashlib.sha256(der.stdout).hexdigest()
            if p['id'] in people or fingerprint in keys: raise ValueError('duplicate reviewer/key')
            if p['role'] not in {'TECHNICAL','QA','SECURITY','OWNER','RELEASE'}: raise ValueError('invalid role')
            people[p['id']]=p;keys.add(fingerprint)
        if not data.get('producer_ids'): raise ValueError('producer identities required')
        for record in json.loads(records.read_text()) if records else []:
            msg=record['statement']; p=people.get(msg['reviewer_id'])
            if not p or p['id'] in data['producer_ids'] or p['role']!=msg['role']: raise ValueError('reviewer not independent or authorized')
            if msg['binding']!=binding: raise ValueError('stale approval binding')
            now=datetime.datetime.now(datetime.timezone.utc)
            issued=datetime.datetime.fromisoformat(msg['issued_at']); expires=datetime.datetime.fromisoformat(msg['expires_at'])
            if not issued<=now<expires: raise ValueError('expired or future approval')
            if msg['decision']!='APPROVE': raise ValueError('unsupported approval decision')
            with tempfile.TemporaryDirectory() as t:
                t=pathlib.Path(t);(t/'key').write_text(p['public_key']);(t/'msg').write_bytes(canonical(msg));(t/'sig').write_bytes(base64.b64decode(record['signature'],validate=True))
                r=subprocess.run(['openssl','pkeyutl','-verify','-pubin','-inkey',str(t/'key'),'-rawin','-in',str(t/'msg'),'-sigfile',str(t/'sig')],capture_output=True,timeout=10)
                if r.returncode: raise ValueError('invalid signature')
            k=(msg['target'],msg['role'])
            if k in self.approved: raise ValueError('duplicate approval')
            self.approved[k]=p['id']
    def has(self,target,roles):
        ids=[self.approved.get((target,r)) for r in roles]
        return all(ids) and len(set(ids))==len(ids)

def criterion(statuses, approved):
    if not statuses: return 'NOT RUN'
    if 'FAIL' in statuses: return 'FAIL' if approved else 'FAILED EVIDENCE'
    if all(s=='PASS' for s in statuses) and approved: return 'PASS'
    if any(s in ('PASS','FAIL') for s in statuses): return 'PARTIAL'
    return 'BLOCKED' if 'BLOCKED' in statuses else 'NOT RUN'

def aggregate(states):
    if 'FAIL' in states: return 'FAIL'
    if 'FAILED EVIDENCE' in states: return 'FAILED EVIDENCE'
    if states and all(s=='PASS' for s in states): return 'PASS'
    if 'BLOCKED' in states: return 'BLOCKED'
    if any(s in ('PASS','PARTIAL') for s in states): return 'PARTIAL'
    return 'NOT RUN'

def release(states, blockers, approved):
    if 'FAIL' in states or 'FAILED EVIDENCE' in states: return 'APPROVAL FAILED',1
    if states and all(s=='PASS' for s in states) and all(blockers) and approved: return 'APPROVED',0
    return 'APPROVAL BLOCKED',2
