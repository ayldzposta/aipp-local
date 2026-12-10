import json,zipfile,hashlib
from pathlib import Path
import kdg_assessment as k
ROOT=Path(__file__).resolve().parents[1]
def run():
    k.run(ROOT); a=json.loads((ROOT/'conformance/KDG_FIX1_ACCEPTANCE_2972583.json').read_text()); m=json.loads((ROOT/'conformance/FNR_2972584.json').read_text()); k.require(m['production_approval']=='BLOCKED' and m['gaps_closed']==m['production_po_closed']==m['normative_promotion']==0 and m['independent_approval'] is False,'scope')
    p=ROOT/'audit-history/aiplus-evidence-2972583-Fix1.zip'; k.require(k.H(p.read_bytes())==a['evidence_sha256']=='e05fb45c97836f376b4ee22fdb0127bcfb28eded8649329fb1126e39f196695c','archive')
    with zipfile.ZipFile(p) as z:
        prefix='aiplus-evidence-2972583/'; files={n[len(prefix):]:z.read(n) for n in z.namelist() if not n.endswith('/')}; k.require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'ZIP'); sums={n.removeprefix('./'):h for h,n in (l.split('  ',1) for l in files['SHA256SUMS'].decode().splitlines())}; k.require(sums=={n:k.H(b) for n,b in files.items() if n!='SHA256SUMS'},'hashes'); r=json.loads(files['gate/report.json']); k.require(r['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==592,'inventory'); k.require(k.H(files['kdg-graph.json'])==a['graph_sha256'],'graph')
    for n,h in a['source_sha256'].items():
        if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: k.require(k.H((ROOT/n).read_bytes())==h,'drift '+n)
    print('FNR baseline integrity PASS; universal non-vacuity OPEN')
if __name__=='__main__': run()
