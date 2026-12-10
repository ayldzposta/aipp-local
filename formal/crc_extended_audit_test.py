import unittest
import crc_extended_audit as e
class Extended(unittest.TestCase):
 def test_exact(self):
  lines=[f"'{n}' does not depend on any axioms" for n in e.a.expected()]
  lines[76:76]=[f"'_private._stdin.0.AIpp.CRE.{n}' does not depend on any axioms" for n in e.p.PRIVATE]
  s='\n'.join(lines); e.audit(s)
  for bad in [s.replace('boundedInduction','wrong'),s+'\nextra',s.replace('does not depend on any axioms','depends on axioms: [propext]',1),'\n'.join(lines[:-1]),s.replace('rendererConditional','wrong'),s.replace("rendererConditional' does not depend on any axioms","rendererConditional' depends on axioms: [sorryAx]")]:
   with self.assertRaises(ValueError): e.audit(bad)
