import unittest,json
import fnr2_audit as f
class FNR2(unittest.TestCase):
 def test_baseline(self): self.assertIn('kdg2-graph.json',f.baseline())
 def test_inventory(self):
  r=f.review(f.baseline()); self.assertEqual(len({x['theorem'] for x in r['rows']}),202); self.assertEqual(r['unreviewed'],172)
 def test_missing_stage(self):
  b=f.baseline(); g=json.loads(b['kdg2-graph.json']); g['stages'].pop('ftc'); b['kdg2-graph.json']=json.dumps(g).encode()
  with self.assertRaises(ValueError): f.review(b)
 def test_axiom_mutation(self):
  b=f.baseline(); g=json.loads(b['kdg2-graph.json']); g['stages']['ftc']['roots']['AIpp.FTC.rowSound']['axioms']=['sorryAx']; b['kdg2-graph.json']=json.dumps(g).encode()
  with self.assertRaises(ValueError): f.review(b)
