import unittest,lip99_audit as l
class LIP(unittest.TestCase):
 def test_baseline(self): l.baseline()
 def test_exact(self): l.audit(self.log())
 def log(self): return '\n'.join(f"'{n}' does not depend on any axioms" for n in ['AIpp.MLR.'+x for x in ('retirementLength','stepMonotone','runMonotone')]+['AIpp.LIP99.'+x for x in l.NAMES])
 def test_mutations(self):
  s=self.log()
  for x in (s+'\n'+s.splitlines()[0],s.replace('any axioms','axioms: [sorryAx]',1),s.split('\n',1)[1]):
   with self.assertRaises(ValueError): l.audit(x)
