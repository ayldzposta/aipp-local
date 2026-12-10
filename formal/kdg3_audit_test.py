import unittest,json
import kdg3_audit as d
class KDG3(unittest.TestCase):
 def test_baseline_inventory(self):
  f=d.baseline(); self.assertEqual(sum(map(len,d.inventory(f).values())),227)
 def test_axiom_mutation(self):
  f=d.baseline(); r=json.loads(f['ecr11-review.json']); r['theorems']['AIpp.LIP99.disjoint']='depends on axioms: [propext]'; f['ecr11-review.json']=json.dumps(r).encode()
  with self.assertRaises(ValueError): d.inventory(f)
 def test_missing_dependency(self):
  with self.assertRaises(ValueError): d.k.validate({'a':{'kind':'theorem','deps':['b']}},{'a':[]})
 def test_duplicate(self):
  with self.assertRaises(ValueError): d.k.parse('KDG\ta\ttheorem\t\nKDG\ta\ttheorem\t')
 def test_graph_mutation(self):
  with self.assertRaises(ValueError): d.k.compare(b'a',b'b')
