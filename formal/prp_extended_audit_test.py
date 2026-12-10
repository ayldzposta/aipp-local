import unittest
import prp_extended_audit as e
class PRP(unittest.TestCase):
 def test_binding(self):e.baseline()
 def test_extended(self):
  lines=e.public_records()
  for i,ns,names in [(76,'CRE',e.p.e.previous.p.PRIVATE),(103,'URC',e.p.e.previous.PRIVATE),(122,'UDC',e.p.e.PRIVATE)]:
   lines[i:i]=[f"'_private._stdin.0.AIpp.{ns}.{n}' does not depend on any axioms" for n in names]
  e.audit('\n'.join(lines))
  for bad in [lines[:-1],lines+['extra'],lines[:157]+[lines[158],lines[157]]+lines[159:],lines[:-1]+[lines[-1].replace('does not depend on any axioms','depends on axioms: [propext]')]]:
   with self.assertRaises(ValueError):e.audit('\n'.join(bad))
 def test_production_mutations(self):
  ns=e.a.inventory();rows=[f'{n}\t{n}\t{n}' for n in ns];lean=[f'{n}\t{n}' for n in ns];e.a.compare(rows,lean)
  for bad in [rows[:-1],rows+['extra'],rows[:1]+rows[:1]+rows[2:], [rows[1],rows[0]]+rows[2:],['0\t00\t0']+rows[1:],['0\t0\t00']+rows[1:],['0\t00\t00']+rows[1:],rows[:-1]+['9223372036854775806\t9223372036854775806\t9223372036854775806']]:
   with self.assertRaises(ValueError):e.a.compare(bad,lean)
  for bad in [lean[:-1],lean+['extra'],lean[:1]+lean[:1]+lean[2:], [lean[1],lean[0]]+lean[2:],['0\t00']+lean[1:]]:
   with self.assertRaises(ValueError):e.a.compare(rows,bad)
  with self.assertRaises(ValueError):e.a.compare(['0\t00\t00']+rows[1:],['0\t00']+lean[1:])
