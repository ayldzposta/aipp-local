import unittest
import cre_audit as a
class CRE(unittest.TestCase):
 def test_baseline(self): a.baseline()
 def test_exact(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in a.expected()]+['CRE replay PASS']); a.audit(s)
  with self.assertRaises(ValueError): a.audit(s.replace('CRE replay PASS',''))
 def test_axiom_reject(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in a.expected()]+['CRE replay PASS'])
  with self.assertRaises(ValueError): a.audit(s.replace('does not depend on any axioms','depends on axioms: [sorryAx]',1))
