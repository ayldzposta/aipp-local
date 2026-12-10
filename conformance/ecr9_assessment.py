"""Consolidate pinned historical evidence, not a production proof."""
import json, re, zipfile, sys
from collections import Counter
from pathlib import Path
import fcr_assessment as f
import ctr_fix1
ROOT=f.ROOT
H=f.H
require=f.require
PIN='4cd904822cb39dda3c7840376a6414aa232344e3b05d15993cafafe012ee3070'
EXCEPT={'Cargo.toml','Cargo.lock','conformance/source_inventory.py'}
def archive():
    p=ROOT/'audit-history/aiplus-evidence-2972585.zip'
    require(H(p.read_bytes())==PIN,'archive pin')
    with zipfile.ZipFile(p) as z:
        prefix='aiplus-evidence-2972585/'
        require(z.testzip() is None and len(z.namelist())==len(set(z.namelist())) and all(n.startswith(prefix) for n in z.namelist()),'archive structure')
        files={n[len(prefix):]:z.read(n) for n in z.namelist() if not n.endswith('/')}
    pairs=[l.split('  ',1) for l in files['SHA256SUMS'].decode().splitlines()]
    sums={n.removeprefix('./'):h for h,n in pairs}
    require(len(pairs)==len(sums)==156 and sums=={n:H(b) for n,b in files.items() if n!='SHA256SUMS'},'hash coverage')
    return files

def layers(graph,fnr,fcr,expected_fnr,manifest):
    import fnr_audit
    require(fnr==expected_fnr and fnr['rows']==fnr_audit.review(graph),'FNR continuity')
    require(fcr==f.review(fnr,manifest),'FCR continuity')
    rows=fcr['rows']; require(len(rows)==len({r['theorem'] for r in rows})==187,'roots')
    require(sum(not r['axioms'] for r in rows)==148,'axioms')
    a=Counter(r['review'] for r in rows); b=Counter(r['correspondence']['status'] for r in rows)
    require(a=={'UNREVIEWED':172,'SELECTED_PREMISE_WITNESS':8,'NEGATIVE_PROPERTY':5,'REFLEXIVE':1,'DEFINITIONAL_EQUALITY':1},'FNR counts')
    require(b=={'UNREVIEWED':175,'PARTIAL_MAPPING':12},'FCR counts')
    return {'roots':187,'axiom_free':148,'fnr':dict(a),'fcr':dict(b),'overlap':sum(r['review']!='UNREVIEWED' and r['correspondence']['status']=='PARTIAL_MAPPING' for r in rows)}

def scope(m,old):
    require(m['version']=='0.1.29-rc.7.2.5.86' and m['production_approval']=='BLOCKED' and m['independent_approval'] is False and m['gaps_closed']==m['production_po_closed']==m['normative_promotion']==0 and m['mechanized_linkage']=='OPEN' and m['universal_non_vacuity']=='OPEN','scope')
    for k in ('gaps','proof_obligations','counts','blockers','fr035'): require(m[k]==old[k],k)

def run(out=None):
    f.run(); files=archive(); load=lambda n:json.loads(files[n]); local=lambda n:json.loads((ROOT/'conformance'/n).read_text())
    m=local('ECR9_2972586.json'); scope(m,local('ECR8_2972582.json'))
    a=local('FCR_ACCEPTANCE_2972585.json'); require(a['evidence_sha256']==PIN and a['baseline']=='ACCEPTED_SCOPED' and a['production_approval']=='BLOCKED','acceptance')
    r=load('gate/report.json'); at=load('REQUIREMENT_STATUS.json'); require(r['version']=='0.1.29-rc.7.2.5.85' and len(r['source_sha256'])==606 and r['source_sha256']==a['source_sha256'],'source inventory')
    for n,h in r['source_sha256'].items():
        if n not in EXCEPT: require(H((ROOT/n).read_bytes())==h,'source drift '+n)
    ctr_fix1.check(r,at,1,2,local('CTR_LOCAL_ACCEPTANCE_2972565.json')['functional_ids'])
    require(at['counts']==m['counts'] and at['blockers']==m['blockers'] and at['binding']==a['atomic_binding'],'atomic continuity')
    require(len(at['results'])==len({x['id'] for x in at['results']})==450 and Counter(x['status'] for x in at['results'])==at['counts'],'atomic rows')
    for n,k in [('report.json','report_sha256'),('source-results.json','source_results_sha256')]: require(H(files['gate/'+n])==at['provenance'][k],'provenance')
    for k in ('version','platform','binary_sha256'): require(r[k]==at['provenance'][k],'provenance '+k)
    modes=('default','arena','reserve','all_dead','combined'); require(set(at['provenance']['msrv_and_freeze_sha256'])=={'msrv-'+x+'.txt' for x in modes}|{'freeze.txt'},'mode inventory')
    for n,h in at['provenance']['msrv_and_freeze_sha256'].items(): require(H(files[n])==h,'mode hash')
    for mode in modes:
        rows=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',files['msrv-'+mode+'.txt'].decode()); require(len(rows)==107 and all(x[0]=='ok' and x[2]==x[3]=='0' for x in rows) and sum(int(x[1]) for x in rows)==772,'mode '+mode)
    for n,c in [('conformance-tests.log',102),('formal-tests.log',52)]: require(re.search(r'Ran '+str(c)+r' tests? in ',files[n].decode()) and re.search(r'^OK$',files[n].decode(),re.M),'Python '+n)
    require(len(r['supplementary_atomic_evidence'])==56 and files['fcr-full-verification.log'].decode().splitlines()[-1]=='FULL_EXIT_CODE=0','regression')
    expected,manifest=f.load(); graph=load('kdg-graph.json')
    with zipfile.ZipFile(ROOT/'audit-history/aiplus-evidence-2972584-Fix1.zip') as z:
        for n in ('kdg-graph.json','fnr-review.json'): require(files[n]==z.read('aiplus-evidence-2972584/'+n),'baseline '+n)
    result=layers(graph,load('fnr-review.json'),load('fcr-review.json'),expected,manifest)
    result.update({'baseline':'ACCEPTED_SCOPED','source_inventory':606,'production_approval':'BLOCKED','mechanized_linkage':'OPEN','universal_non_vacuity':'OPEN','atomic_binding_recomputed':False,'independent_approval':False})
    if out: Path(out).write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
    print('ECR9 consolidation PASS; 187 roots; 15 FNR classified; 12 FCR partial; production BLOCKED')
if __name__=='__main__': run(sys.argv[1] if len(sys.argv)>1 else None)
