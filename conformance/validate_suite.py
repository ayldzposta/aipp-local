import csv,json,pathlib,sys
p=pathlib.Path(__file__).parent
parents=list(csv.DictReader(open(p/'PARENT_RTM.csv'))); req=list(csv.DictReader(open(p/'ATOMIC_RTM.csv'))); cases=json.loads((p/'fixtures.json').read_text())
checks={
'parent_count':len(parents)==230,
'parent_coverage':{r['parent'] for r in req}=={r['parent_id'] for r in parents},
'unique_requirements':len({r['id'] for r in req})==len(req),
'unique_fixtures':len({c['id'] for c in cases})==len(cases),
'linked_product_cases':all(any(c['id']==r['test'] and c['requirement']==r['id'] for c in cases) for r in req if r['kind']=='PROPOSED_ATOMIC'),
'nonempty_fields':all(all(str(v).strip() for v in r.values()) for r in req+cases),
'no_false_pass':all(c['status']=='NOT-RUN' for c in cases),
'library_coverage':sum(c['mode']=='api-scenario' for c in cases)==45,
'security_coverage':sum(c['mode']=='security-scenario' for c in cases)==10,
'principles_separate':sum(r['kind']=='DESIGN_PRINCIPLE' for r in req)==20}
print(json.dumps(checks,indent=2));sys.exit(not all(checks.values()))
