import unittest,json
import fnr3_audit as a
class ReviewTests(unittest.TestCase):
 @classmethod
 def setUpClass(cls): cls.f=a.baseline()
 def test_review(self): self.assertEqual(a.review(self.f)['new_classified'],25)
 def test_graph_mutation(self):
  f=dict(self.f); f['kdg3-graph.json']+=b' '; self.assertRaises(ValueError,a.review,f)
 def test_historical_mutation(self):
  f=dict(self.f); r=json.loads(f['fnr2-review.json']); r['rows'][0]['new_review']='MUTATED'; f['fnr2-review.json']=json.dumps(r).encode(); self.assertRaises(ValueError,a.review,f)
 def test_missing_label(self):
  v=a.LABELS['LIP99'].pop('disjoint')
  try: self.assertRaises(ValueError,a.review,self.f)
  finally: a.LABELS['LIP99']['disjoint']=v
