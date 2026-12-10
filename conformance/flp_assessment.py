import hashlib,json,re,zipfile
from pathlib import Path
import elc_assessment,ctr_fix1
ROOT=Path(__file__).resolve().parents[1]
H=lambda b:hashlib.sha256(b).hexdigest()
def require(ok,msg):
    if not ok: raise ValueError(msg)
def scope(m):
    require(m['formal_baseline']==82 and m['production_approval']=='BLOCKED' and m['production_correspondence']=='OPEN' and m['gaps_closed']==m['normative_promotion']==0,'scope')
    require([x['id'] for x in m['requirements']]==[f'FLP-{i:02}' for i in range(1,21)],'requirements')
def run(root=ROOT):
    elc_assessment.run(root)
    load=lambda n:json.loads((root/'conformance'/n).read_text())
    scope(load('FLP_2972569.json')); a=load('ELC_ACCEPTANCE_2972568.json')
    p=root/'audit-history/aiplus-evidence-2972568.zip'
    require(H(p.read_bytes())==a['evidence_archive_sha256']=='60a7c9e4cd35a84171d6559af3fc0037bd19501c5715aee2a35122ab42d747c6','archive')
    require(a['baseline']=='ACCEPTED_SCOPED' and a['independent_approval'] is False and a['production_approval']=='BLOCKED' and a['formal']==82 and a['axiom_free']==43 and a['gaps_closed']==a['normative_promotion']==0,'acceptance')
    with zipfile.ZipFile(p) as z:
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())),'CRC')
        require(a['evidence_files_sha256']==json.loads(z.read('EVIDENCE_SHA256.json'))=={n:H(z.read(n)) for n in z.namelist() if n!='EVIDENCE_SHA256.json'},'evidence hashes')
        r=json.loads(z.read('gate/report.json')); at=json.loads(z.read('REQUIREMENT_STATUS.json'))
        require(a['source_sha256']==r['source_sha256'] and len(a['source_sha256'])==434,'source inventory')
        for n,h in a['source_sha256'].items():
            if n not in {'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}: require(H((root/n).read_bytes())==h,'drift '+n)
        ctr_fix1.check(r,at,1,2,load('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
        require(at['binding']==a['atomic_binding'],'atomic binding')
        for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(z.read('gate/'+n))==at['provenance'][k],'provenance')
        for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(H(z.read(n))==h,'mode hash')
        for mode in ('default','arena','reserve','all_dead','combined'):
            rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',z.read('msrv-'+mode+'.txt').decode()); require(sum(int(x[1]) for x in rows)==651 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows),'mode')
        require(z.read('elc-full-verification.log').decode().splitlines()[-1]=='VERIFY_EXIT_CODE=0','exit')
    print('FLP integrity PASS; ELC bound; gaps OPEN')
if __name__=='__main__': run()
