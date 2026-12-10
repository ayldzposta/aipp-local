"""Normalize legacy producer exit only after fresh, complete blocked evidence."""
import json,hashlib,sys
from pathlib import Path
from source_inventory import validate_source_hashes,release_version
ROOT=Path(__file__).resolve().parents[1]
def require(ok,msg):
    if not ok: raise ValueError(msg)
def check(r,a,rc,code,expected_ids):
    require(rc==1 and code==2,'unexpected producer/atomic exit')
    require(r['gate']==a['gate']=='APPROVAL BLOCKED' and a['exit_code']==2 and a['evidence_integrity_checked'] is True,'invalid blocked evidence')
    ids=[x['id'] for x in r['results']]
    require(len(ids)==len(set(ids))==298 and set(ids)==set(expected_ids) and all(x['status']=='PASS' for x in r['results']),'functional inventory')
    require(a['counts']=={'BLOCKED':22,'PARTIAL':43,'SCOPE REVIEW':380,'NOT RUN':5} and len(a['blockers'])==10 and all(x['evaluated_status']=='OPEN' for x in a['blockers']),'atomic drift')
def run(folder,rc,code):
    load=lambda p:json.loads(p.read_text())
    r=load(folder/'gate/report.json'); a=load(folder/'REQUIREMENT_STATUS.json'); baseline=load(ROOT/'conformance/CTR_LOCAL_ACCEPTANCE_2972565.json')
    require(hashlib.sha256((ROOT/'audit-history/aiplus-evidence-2972565.zip').read_bytes()).hexdigest()==baseline['evidence_sha256'],'historical archive binding')
    check(r,a,rc,code,baseline['functional_ids'])
    validate_source_hashes(ROOT,r['source_sha256']); require(r['version']==release_version(ROOT),'version')
    for name,key in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]:
        require(hashlib.sha256((folder/'gate'/name).read_bytes()).hexdigest()==a['provenance'][key],'report binding')
    print('CTR Fix1 verification PASS; source inventory='+str(len(r['source_sha256']))+'; production BLOCKED')
if __name__=='__main__': run(Path(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]))
