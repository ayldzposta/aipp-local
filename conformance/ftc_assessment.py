import json,zipfile
import mcb_assessment as m
ROOT=m.ROOT
H=m.H
require=m.e.require
def run():
    m.run()
    a=json.loads((ROOT/'conformance/MCB_ACCEPTANCE_2972587.json').read_text())
    p=ROOT/'audit-history/aiplus-evidence-2972587.zip'
    require(H(p.read_bytes())==a['evidence_sha256']=='6d9ed294fdcba0e99eaf78924cdaac410e3cee58ac2cea3dbbef85cf06075f39','archive pin')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive structure')
        f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
    pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
    sums={n.removeprefix('./'):h for h,n in pairs}
    require(len(pairs)==len(sums)==167 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage')
    require(json.loads(f['gate/report.json'])['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==620,'source binding')
    for n,h in a['source_sha256'].items():
        if n not in m.e.EXCEPT: require(H((ROOT/n).read_bytes())==h,'source drift '+n)
    require(H(f['mcb-witness.tsv'])==a['witness_sha256'],'witness binding')
    s=json.loads((ROOT/'conformance/FTC_2972588.json').read_text())
    require(s['production_approval']=='BLOCKED' and s['universal_correspondence']=='OPEN' and s['independent_approval'] is False and s['gaps_closed']==s['production_po_closed']==s['normative_promotion']==0,'scope')
    print('FTC baseline integrity PASS; universal correspondence OPEN')
if __name__=='__main__': run()
