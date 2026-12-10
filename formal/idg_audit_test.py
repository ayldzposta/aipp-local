import unittest
import idg_audit as a
class IDG(unittest.TestCase):
 def test_baseline(self): self.assertIn('dcp-review.json',a.baseline())
 def test_exact(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in a.expected()]+['IDG replay PASS']);a.audit(s)
  for bad in [s.replace('does not depend on any axioms','depends on axioms: [propext]',1),s+'\nextra',s.split('\n',1)[1]]:
   with self.assertRaises(ValueError): a.audit(bad)
 def test_inventory(self): self.assertEqual(len(set(a.expected())),38)
