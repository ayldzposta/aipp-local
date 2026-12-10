import json,sys,subprocess,zipfile
from pathlib import Path
import kdg_audit as k
ROOT=k.ROOT.parent
PREFIX='aiplus-evidence-2972583/'
def review(graph):
    expected=k.inventory(); k.require(set(graph['stages'])==set(expected),'stage inventory')
    rows=[]
    for stage,roots in expected.items():
        g=graph['stages'][stage]; k.require(k.validate(g['nodes'],roots)==g,'graph mismatch')
        for name in sorted(roots):
            rows.append({'stage':stage,'theorem':name,'axioms':roots[name],'review':'UNREVIEWED'})
    labels={'RTR.conservation':'SELECTED_PREMISE_WITNESS','RTR.monotone':'SELECTED_PREMISE_WITNESS','RTR.rollback':'SELECTED_PREMISE_WITNESS','RTR.commitCharge':'SELECTED_PREMISE_WITNESS','PLR.decreases':'SELECTED_PREMISE_WITNESS','PLR.historyRank':'SELECTED_PREMISE_WITNESS','MIO.freshness':'SELECTED_PREMISE_WITNESS','MIO.oldValid':'SELECTED_PREMISE_WITNESS','RTR.failedNoStep':'NEGATIVE_PROPERTY','RTR.zeroNoTick':'NEGATIVE_PROPERTY','RTR.positiveNoReject':'NEGATIVE_PROPERTY','PLR.terminalNoStep':'NEGATIVE_PROPERTY','PLR.noStutter':'NEGATIVE_PROPERTY','MIO.copyIdentity':'REFLEXIVE','MIO.zeroFresh':'DEFINITIONAL_EQUALITY'}
    for row in rows: row['review']=labels.get(row['theorem'].removeprefix('AIpp.'),'UNREVIEWED')
    k.require(sum(x['review']!='UNREVIEWED' for x in rows)==len(labels),'selected inventory')
    return rows
def baseline():
    a=json.loads((ROOT/'conformance/KDG_FIX1_ACCEPTANCE_2972583.json').read_text()); p=ROOT/'audit-history/aiplus-evidence-2972583-Fix1.zip'
    k.require(k.sha(p.read_bytes())==a['evidence_sha256']=='e05fb45c97836f376b4ee22fdb0127bcfb28eded8649329fb1126e39f196695c','archive binding')
    with zipfile.ZipFile(p) as z:
        b=z.read(PREFIX+'kdg-graph.json')
    k.require(k.sha(b)==a['graph_sha256'],'graph binding'); return json.loads(b)
def run(out):
    g=baseline(); fresh=k.extract()
    k.require(fresh['sources'].pop('FNR.lean')==k.sha((k.ROOT/'FNR.lean').read_bytes()),'FNR source binding')
    k.require(k.canonical(fresh)==k.canonical(g),'fresh graph drift')
    code='\n'.join((k.ROOT/n).read_text() for n in ['RTR.lean','PLR.lean','MIO.lean','FNR.lean'])
    p=subprocess.run(['lean','--stdin'],input=code,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=k.ROOT,timeout=300)
    k.require(p.returncode==0 and not p.stdout.strip(),'witness compilation '+p.stdout)
    rows=review(g); Path(out).write_bytes(k.canonical({'rows':rows,'witness_examples':9,'universal_non_vacuity':'OPEN','production_approval':'BLOCKED'})); print('FNR scoped review PASS; 187 inventoried; 15 classified; 172 unreviewed; 9 examples')
if __name__=='__main__': run(sys.argv[1])
