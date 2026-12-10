"""Source-bound partial correspondence only; no mechanized refinement."""
import json, hashlib, zipfile, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
PIN='6f14db0f5a0ee47afc25d9189cbdf32f78499ec227257fe88324266993a0ab02'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
def require(ok,msg):
    if not ok: raise ValueError(msg)
def baseline():
    p=ROOT/'audit-history/aiplus-evidence-29725102.zip'
    require(H(p.read_bytes())==PIN,'baseline pin')
    with zipfile.ZipFile(p) as z:
        ns=z.namelist(); prefix='aiplus-evidence-29725102/'
        require(z.testzip() is None and len(ns)==len(set(ns)) and all(n.startswith(prefix) and '..' not in Path(n).parts for n in ns),'archive')
        f={n[len(prefix):]:z.read(n) for n in ns if not n.endswith('/')}
    pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]; sums={n.removeprefix('./'):h for h,n in pairs}
    require(len(pairs)==len(sums)==227 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'manifest')
    gate=json.loads(f['gate/report.json']); require(gate['gate']=='APPROVAL BLOCKED','gate')
    for n,h in gate['source_sha256'].items():
        if n not in EXCEPT: require(H((ROOT/n).read_bytes())==h,'source drift '+n)
    return f

def review(f,m):
    g=json.loads(f['kdg3-graph.json']); fn=json.loads(f['fnr3-review.json']); old=json.loads(f['fcr-review.json'])
    require(H(f['kdg3-graph.json'])==fn['graph_sha256'],'graph binding')
    inv={r['theorem']:r for r in fn['rows']}; require(len(inv)==len(fn['rows'])==227,'inventory')
    prior={r['theorem']:r['correspondence'] for r in old['rows'] if r['correspondence']['status']=='PARTIAL_MAPPING'}
    by={r['theorem']:r for r in m}; require(len(prior)==12 and len(by)==len(m)==31 and not set(by)&set(prior) and set(by)|set(prior)<=set(inv),'mapping inventory')
    for n,r in by.items():
        require(r['status']=='PARTIAL_MAPPING' and r['property'].strip() and r['limitation'].strip(),'scope')
        require(len(r['references'])==3 and len(r['evidence'])==2,'references')
        for ref,folder in zip(r['references'],('formal','src','tests')):
            p=Path(ref['path']); require(not p.is_absolute() and p.parts[0]==folder and '..' not in p.parts,'path')
            b=(ROOT/p).read_bytes(); require(H(b)==ref['sha256'] and ref['anchor'] in b.decode(),'source binding')
        require(r['references'][0]['anchor']=='theorem '+n.split('.')[-1]+' ','theorem anchor')
        for e in r['evidence']: require(e['path'] in f and H(f[e['path']])==e['sha256'],'evidence binding')
    return dict(inventory=227,historical_partial=12,new_partial=31,unreviewed=184,rows=[dict(theorem=n,stage=r['stage'],axioms=r['axioms'],correspondence=by.get(n,prior.get(n,{'status':'UNREVIEWED'}))) for n,r in sorted(inv.items())],mechanized_linkage='OPEN',production_approval='BLOCKED',gaps_closed=0,production_po_closed=0,normative_promotion=0)
def mappings(): return json.loads((ROOT/'conformance/FCR2_29725103.json').read_text())
def run(out):
    r=review(baseline(),mappings()); Path(out).write_text(json.dumps(r,sort_keys=True,indent=2)+'\n'); print('FCR2 scoped review PASS; 227 inventoried; 43 partial mappings; 184 unreviewed; mechanized linkage OPEN')
if __name__=='__main__': run(sys.argv[1])
