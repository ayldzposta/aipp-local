import unittest
import crc_audit as a
class CRC(unittest.TestCase):
 def test_baseline(self): a.baseline()
 def test_exact(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in a.expected()]+['CRC replay PASS']); a.audit(s)
  with self.assertRaises(ValueError): a.audit(s.replace('CRC replay PASS',''))
 def test_axiom_reject(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in a.expected()]+['CRC replay PASS'])
  with self.assertRaises(ValueError): a.audit(s.replace('does not depend on any axioms','depends on axioms: [sorryAx]',1))
