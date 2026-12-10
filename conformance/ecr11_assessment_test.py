import unittest,json
import ecr11_assessment as e
class Review(unittest.TestCase):
 @classmethod
 def setUpClass(cls):cls.f=e.archive()
 def test_baseline(self):self.assertEqual(e.review(self.f)['static_total'],227)
 def test_axiom_conflict(self):
  f=dict(self.f);f['extra-lean.log']=b"'AIpp.MLR.retirementLength' depends on axioms: [sorryAx]\n"
  with self.assertRaises(ValueError):e.review(f)
 def test_atomic_mutation(self):
  f=dict(self.f);a=json.loads(f['REQUIREMENT_STATUS.json']);a['results'][0]['status']='PASS';f['REQUIREMENT_STATUS.json']=json.dumps(a).encode()
  with self.assertRaises(ValueError):e.review(f)
 def test_generated_mutation(self):
  f=dict(self.f);f['lcp98-review.lean']+=b'\n'
  with self.assertRaises(ValueError):e.review(f)
