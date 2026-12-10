import unittest
import uro_audit as a
class URO(unittest.TestCase):
    def test_sources(self): a.sources()
    def test_mutations(self):
        log='Lean (version 4.19.0, x86_64-unknown-linux-gnu, commit 6caaee842e94, Release)\n'+'\n'.join(a.expected_line(n,ax) for n,ax in a.EXPECTED.items())+'\n'
        a.audit(log)
        for bad in (log+'extra\n',log.replace('4.19.0','4.18.0'),log.replace('does not depend on any axioms','depends on axioms: [sorryAx]',1),log.rsplit('\n',2)[0],log.replace('rootCompleteness','cycleWitness')):
            with self.assertRaises(ValueError): a.audit(bad)
