from source_inventory_test import Inventory
import unittest, tempfile, pathlib, json
import atomic_gate as g
from approval_test import State
class Gate(unittest.TestCase):
 def test_inventory(self): self.assertEqual(len(g.inventory()),450)
 def test_no_evidence(self):
  r=g.evaluate(); self.assertEqual(r['gate'],'APPROVAL BLOCKED'); self.assertFalse(any(x['status']=='PASS' for x in r['results']))
 def test_duplicate(self):
  with self.assertRaises(ValueError): g.unique([{'id':'x'},{'id':'x'}])
 def test_stale(self):
  with tempfile.TemporaryDirectory() as t:
   p=pathlib.Path(t); (p/'report.json').write_text(json.dumps({'version':'0.1.28-hotfix.5'})); (p/'source-results.json').write_text('{}')
   with self.assertRaisesRegex(ValueError,'stale version'): g.evaluate(p)
 def test_failed_evidence(self):
  self.assertEqual(g.criterion(['FAIL'],False),'FAILED EVIDENCE')
  self.assertEqual(g.release(['FAILED EVIDENCE'],[True],False)[1],1)
 def test_coverage(self):
  p={'required':['positive','negative','boundary'],'groups':{'positive':['a'],'negative':['b'],'boundary':['c']}}
  self.assertFalse(g.coverage_complete(p,['a','b','c'],{'a':'PASS','b':'PASS'}))
  self.assertTrue(g.coverage_complete(p,['a','b','c'],dict.fromkeys('abc','PASS')))
 def test_blocker(self):
  self.assertFalse(g.blocker_ready({'complete':False,'requirements':['a']},{'a':'PASS'}))
  self.assertFalse(g.blocker_ready({'complete':True,'requirements':[]},{}))
  self.assertTrue(g.blocker_ready({'complete':True,'requirements':['a']},{'a':'PASS'}))
 def test_missing_msrv(self):
  with tempfile.TemporaryDirectory() as t:
   with self.assertRaisesRegex(ValueError,'missing MSRV'): g.msrv_evidence(pathlib.Path(t)/'gate')
 def test_applicability(self):
  p={'required':['negative'],'groups':{'positive':[],'negative':['n'],'boundary':[]},'applicability':{g:{'status':'REQUIRED' if g=='negative' else 'NOT APPLICABLE','reason':'specific scenario'} for g in ('positive','negative','boundary')}}
  self.assertTrue(g.coverage_complete(p,['n'],{'n':'PASS'}))
  self.assertFalse(g.coverage_complete(p,['n'],{'n':'FAIL'}))
  p['applicability']['boundary']['reason']=''
  with self.assertRaises(ValueError): g.coverage_complete(p,['n'],{'n':'PASS'})
 def test_no_vacuous_coverage(self):
  p={'required':[],'groups':{'positive':[],'negative':[],'boundary':[]}}
  with self.assertRaises(ValueError): g.coverage_complete(p,[],{})
 def test_no_approval_from_readiness(self):
  self.assertEqual(g.criterion(['PASS'],False),'PARTIAL')
  self.assertEqual(g.release(['PARTIAL'],[True],True)[1],2)
if __name__=='__main__': unittest.main()
