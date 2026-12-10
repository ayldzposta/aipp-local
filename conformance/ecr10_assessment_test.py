import unittest
import ecr10_assessment as e
class ECR10(unittest.TestCase):
 def test_scope(self):
  import json
  m=json.loads((e.ROOT/'conformance/ECR10_2972592.json').read_text()); e.scope(m)
  for k,v in [('production_approval','PASS'),('independent_approval',True),('gaps_closed',1),('production_po_closed',1),('normative_promotion',1),('universal_correspondence','CLOSED')]:
   with self.subTest(k=k), self.assertRaises(ValueError): e.scope(dict(m,**{k:v}))
 def test_theorem_inventory(self):
  f=e.archive(); self.assertEqual(len(e.theorem_rows(f)),202)
  with self.assertRaises(ValueError): e.theorem_rows(dict(f,**{'duplicate-lean.log':f['ftc-lean.log']}))
