import json,zipfile
import mcb_assessment as m
import ftc_assessment as prev
ROOT=m.ROOT
H=m.H
require=m.e.require
def run():
    prev.run()
    a=json.loads((ROOT/'conformance/FTC_ACCEPTANCE_2972588.json').read_text())
    p=ROOT/'audit-history/aiplus-evidence-2972588.zip'
    require(H(p.read_bytes())==a['evidence_sha256']=='949c148cf596f46e7cca8208e99db9ad3e8ad5c860b1b7650993610039fba5a1','archive pin')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive structure')
        f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
    pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
    sums={n.removeprefix('./'):h for h,n in pairs}
    require(len(pairs)==len(sums)==172 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage')
    require(json.loads(f['gate/report.json'])['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==628,'source binding')
    for n,h in a['source_sha256'].items():
        if n not in m.e.EXCEPT: require(H((ROOT/n).read_bytes())==h,'source drift '+n)
    require(H(f['mcb-witness.tsv'])=='1ea0c72fe8a68533f05b70b65269a36b9cdfb1d9b6f09187d92d362fde955b82','witness binding')
    s=json.loads((ROOT/'conformance/FTS_2972589.json').read_text())
    require(s['production_approval']=='BLOCKED' and s['universal_correspondence']=='OPEN' and s['independent_approval'] is False and s['gaps_closed']==s['production_po_closed']==s['normative_promotion']==0,'scope')
    print('FTS baseline integrity PASS; universal correspondence OPEN')
if __name__=='__main__': run()
