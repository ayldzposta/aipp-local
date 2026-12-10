import json,zipfile
import mcb_mio_assessment as prev
ROOT=prev.ROOT; H=prev.H; require=prev.require
def run():
 prev.run()
 a=json.loads((ROOT/'conformance/MCB_MIO_ACCEPTANCE_2972590.json').read_text())
 p=ROOT/'audit-history/aiplus-evidence-2972590.zip'
 require(H(p.read_bytes())==a['evidence_sha256']=="19b57128719150f89bbc8da84310b84de47d28e8dcb2165cccf5659e8221d39f",'archive pin')
 with zipfile.ZipFile(p) as z:
  require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'archive structure')
  f={n.split('/',1)[1]:z.read(n) for n in z.namelist() if not n.endswith('/')}
 pairs=[l.split('  ',1) for l in f['SHA256SUMS'].decode().splitlines()]
 sums={n.removeprefix('./'):h for h,n in pairs}
 require(len(pairs)==len(sums)==184 and sums=={n:H(b) for n,b in f.items() if n!='SHA256SUMS'},'hash coverage')
 require(json.loads(f['gate/report.json'])['source_sha256']==a['source_sha256'] and len(a['source_sha256'])==643,'source binding')
 for n,h in a['source_sha256'].items():
  if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}:require(H((ROOT/n).read_bytes())==h,'source drift '+n)
 s=json.loads((ROOT/'conformance/MCB_ECFR_2972591.json').read_text())
 require(s['production_approval']=='BLOCKED' and s['universal_correspondence']=='OPEN' and s['independent_approval'] is False and s['gaps_closed']==s['production_po_closed']==s['normative_promotion']==0,'scope')
 print('MCB-ECFR baseline integrity PASS')
if __name__=='__main__':run()
