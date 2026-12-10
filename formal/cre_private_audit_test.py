import unittest
import cre_private_audit as p
class CREPrivate(unittest.TestCase):
 def test_exact(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in p.a.cru.expected()]+[f"'_private._stdin.0.AIpp.CRE.{n}' does not depend on any axioms" for n in p.PRIVATE]+[f"'AIpp.CRE.{n}' does not depend on any axioms" for n in p.a.NAMES]); p.audit(s)
  for bad in [s.replace('does not depend on any axioms','depends on axioms: [propext]',1),s.replace('boundedInduction','wrong'),s+'\nextra',s.replace("boundedInduction' does not depend on any axioms","boundedInduction' depends on axioms: [sorryAx]")]:
   with self.assertRaises(ValueError): p.audit(bad)
