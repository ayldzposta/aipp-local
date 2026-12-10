"""Source-bound correspondence review; never a mechanized refinement proof."""
import json,zipfile,hashlib,sys
from pathlib import Path
import fnr_assessment as previous
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
require=previous.k.require

def review(fnr,m,root=ROOT):
    require(m['production_approval']=='BLOCKED' and m['gaps_closed']==m['production_po_closed']==m['normative_promotion']==0 and m['independent_approval'] is False,'scope')
    rows=fnr['rows']; names={x['theorem'] for x in rows}; require(len(rows)==len(names)==187,'inventory')
    mappings=m['mappings']; by={x['theorem']:x for x in mappings}; require(len(by)==len(mappings)==12 and set(by)<=names,'mapping inventory')
    for x in mappings:
        require(x['status']=='PARTIAL_MAPPING' and all(x[k].strip() for k in ('state_or_property','observation','limitation')),'mapping scope')
        refs=x['references']; require(len(refs)==3,'references')
        for ref,folder in zip(refs,('formal','src','tests')):
            p=Path(ref['path']); require(p.parts[0]==folder and len(p.parts)==2 and p.name not in ('.','..'),'reference path')
            b=(root/p).read_bytes(); require(H(b)==ref['sha256'] and ref['anchor'] in b.decode(),'reference binding')
        require(refs[0]['anchor']=='theorem '+x['theorem'].split('.')[-1]+' ','theorem anchor')
    return {'rows':[dict(x,correspondence=by.get(x['theorem'],{'status':'UNREVIEWED'})) for x in rows],'mechanized_linkage':'OPEN','production_approval':'BLOCKED'}

def load():
    a=json.loads((ROOT/'conformance/FNR_FIX1_ACCEPTANCE_2972584.json').read_text()); p=ROOT/'audit-history/aiplus-evidence-2972584-Fix1.zip'
    require(H(p.read_bytes())==a['evidence_sha256']=='dca996236945b5eadf8dfa491c29d002967dee56086daccae066f5f6c2ef2c46','archive binding')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED' and (a['accepted'],a['open'])==(12,4),'acceptance')
    with zipfile.ZipFile(p) as z:
        prefix='aiplus-evidence-2972584/'; require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'ZIP')
        require(all(n.startswith(prefix) for n in z.namelist()),'prefix')
        files={n[len(prefix):]:z.read(n) for n in z.namelist() if not n.endswith('/')}
        sums={n.removeprefix('./'):h for h,n in (l.split('  ',1) for l in files['SHA256SUMS'].decode().splitlines())}
        require(sums=={n:H(b) for n,b in files.items() if n!='SHA256SUMS'},'hashes')
        require(json.loads(files['gate/report.json'])['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==600,'source inventory')
        require(H(files['kdg-graph.json'])==a['graph_sha256'] and H(files['fnr-review.json'])==a['review_sha256'],'graph/review binding')
    for n,h in a['source_sha256'].items():
        if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((ROOT/n).read_bytes())==h,'drift '+n)
    sys.path.insert(0,str(ROOT/'formal'))
    import fnr_audit
    g=json.loads(files['kdg-graph.json']); fnr=json.loads(files['fnr-review.json'])
    require(fnr['rows']==fnr_audit.review(g) and fnr['universal_non_vacuity']=='OPEN','FNR continuity')
    return fnr,json.loads((ROOT/'conformance/FCR_2972585.json').read_text())

def run(out=None):
    previous.run(); fnr,m=load(); result=review(fnr,m)
    if out: Path(out).write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
    print('FCR review PASS; 187 inventoried; 12 partial mappings; 175 unreviewed; mechanized linkage OPEN')
if __name__=='__main__': run(sys.argv[1] if len(sys.argv)>1 else None)
