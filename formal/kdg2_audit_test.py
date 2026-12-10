import unittest,copy
import kdg2_audit as m
k=m.k
class KDG2(unittest.TestCase):
 def test_inventory(self): self.assertEqual([len(m.inventory()[s]) for s in m.EXTRA],[3,5,3,4])
 def test_baseline(self): self.assertIn('kdg-graph.json',m.baseline())
 def test_mutations(self):
  original=k.parse('KDG\tT\ttheorem\tD\nKDG\tD\tdefinition\t\n'); expected={'T':[]}
  fresh=k.canonical(k.validate(original,expected))
  for kind in ('missing','unknown','axiom','unreachable','coordinated'):
   with self.subTest(kind=kind),self.assertRaises(ValueError):
    n=copy.deepcopy(original)
    if kind=='missing': del n['D']
    if kind=='unknown': n['D']['deps']=['X']
    if kind=='axiom': n['D']['kind']='axiom'
    if kind=='unreachable': n['X']={'kind':'definition','deps':[]}
    if kind=='coordinated': n['T']['deps']=[]; del n['D']
    k.compare(k.canonical(k.validate(n,expected)),fresh)
 def test_duplicate(self):
  with self.assertRaises(ValueError): k.parse('KDG\tT\ttheorem\t\nKDG\tT\ttheorem\t\n')
