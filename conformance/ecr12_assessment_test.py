import unittest,json
import ecr12_assessment as e
class ECR12(unittest.TestCase):
 @classmethod
 def setUpClass(cls): cls.f=e.archive()
 def test_baseline(self):
  r=e.review(self.f);self.assertEqual((r['static_total'],r['lrc_generated_steps'],r['production_approval']),(227,5,'BLOCKED'))
 def test_mutations(self):
  for k in ('lrc-witness.tsv','lrc-review.lean','lcp98-review.lean','kdg3-graph.json'):
   with self.subTest(k=k):
    f=dict(self.f);f[k]+=b'\n'
    with self.assertRaises(ValueError):e.review(f)
 def test_review_mutations(self):
  for k,field,value in [('fcr2-review.json','mechanized_linkage','CLOSED'),('fnr3-review.json','universal_non_vacuity','CLOSED'),('fcr2-review.json','gaps_closed',1)]:
   with self.subTest(k=k,field=field):
    f=dict(self.f);d=json.loads(f[k]);d[field]=value;f[k]=json.dumps(d).encode()
    with self.assertRaises(ValueError):e.review(f)
 def test_atomic(self):
  f=dict(self.f);d=json.loads(f['REQUIREMENT_STATUS.json']);d['binding']='0'*64;f['REQUIREMENT_STATUS.json']=json.dumps(d).encode()
  with self.assertRaises(ValueError):e.review(f)
