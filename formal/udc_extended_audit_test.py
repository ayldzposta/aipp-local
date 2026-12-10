import unittest
import udc_extended_audit as e
class UDC(unittest.TestCase):
 def test_baseline(self): e.a.baseline(); e.binding()
 def test_public(self):
  s='\n'.join([f"'{n}' does not depend on any axioms" for n in e.a.urc.expected()+['AIpp.UDC.'+n for n in e.a.NAMES]]+['UDC replay PASS']);e.a.audit(s)
  for bad in [s+'\nextra',s.replace('UDC replay PASS',''),s.replace('does not depend on any axioms','depends on axioms: [propext]',1)]:
   with self.assertRaises(ValueError):e.a.audit(bad)
 def test_extended(self):
  lines=[f"'{n}' does not depend on any axioms" for n in e.a.urc.expected()+['AIpp.UDC.'+n for n in e.a.NAMES]]
  for index,ns,names in [(76,'CRE',e.previous.p.PRIVATE),(103,'URC',e.previous.PRIVATE),(122,'UDC',e.PRIVATE)]:
   lines[index:index]=[f"'_private._stdin.0.AIpp.{ns}.{n}' does not depend on any axioms" for n in names]
  s='\n'.join(lines);e.audit(s)
  for bad in [s+'\nextra','\n'.join(lines[:-1]),s.replace('subAdd10','wrong'),s.replace('does not depend on any axioms','depends on axioms: [sorryAx]',1),'\n'.join(lines[:122]+[lines[123],lines[122]]+lines[124:])]:
   with self.assertRaises(ValueError):e.audit(bad)
