import unittest
import urc_extended_audit as e
class Extended(unittest.TestCase):
 def test_exact(self):
  lines=[f"'{n}' does not depend on any axioms" for n in e.a.expected()]
  lines[76:76]=[f"'_private._stdin.0.AIpp.CRE.{n}' does not depend on any axioms" for n in e.p.PRIVATE]
  lines[103:103]=[f"'_private._stdin.0.AIpp.URC.{n}' does not depend on any axioms" for n in e.PRIVATE]
  s='\n'.join(lines); e.audit(s)
  for bad in [s.replace('nextBound','wrong'),s+'\nextra',s.replace('does not depend on any axioms','depends on axioms: [propext]',1),'\n'.join(lines[:-1]),s.replace("split10' does not depend on any axioms","split10' depends on axioms: [sorryAx]"),'\n'.join(lines[:103]+[lines[104],lines[103]]+lines[105:])]:
   with self.assertRaises(ValueError): e.audit(bad)
