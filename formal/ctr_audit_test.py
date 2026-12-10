import unittest
from ctr_audit import audit,sources,EXPECTED
LOG='Lean (version 4.19.0, x86_64-unknown-linux-gnu, commit 6caaee842e94, Release)\n'+''.join("'%s' %s\n"%(n,'depends on axioms: [propext]' if a else 'does not depend on any axioms') for n,a in EXPECTED.items())
class Audit(unittest.TestCase):
    def test_valid(self): sources(); audit(LOG)
    def test_mutations(self):
        for s in (LOG.replace('propext','sorryAx'),LOG.replace('propext','propext, propext'),LOG.replace('4.19.0','4.19.1'),LOG+'warning\n',LOG+LOG.splitlines()[1]+'\n', '\n'.join(LOG.splitlines()[:-1]),LOG.replace('projection','other'),LOG.replace('propext','Classical.choice')):
            with self.subTest(s=s), self.assertRaises(ValueError): audit(s)
