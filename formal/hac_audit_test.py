import unittest
import hac_audit as a
class HAC(unittest.TestCase):
    def test_sources(self): a.sources()
    def test_log_mutations(self):
        log='Lean (version 4.19.0, x86_64-unknown-linux-gnu, commit 6caaee842e94, Release)\n'+'\n'.join(a.expected_line(n,ax) for n,ax in a.EXPECTED.items())+'\n'
        a.audit(log)
        for bad in (log+'extra\n',log.replace('4.19.0','4.18.0'),log.replace('does not depend on any axioms','depends on axioms: [sorryAx]',1),log.rsplit('\n',2)[0],log.replace('reclamationPreservation','allocationPreservation')):
            with self.assertRaises(ValueError): a.audit(bad)
    def test_exact_axiom_binding(self):
        header='Lean (version 4.19.0, x86_64-unknown-linux-gnu, commit 6caaee842e94, Release)\n'
        lines=["'AIpp.HAC.allocationPreservation' does not depend on any axioms", "'AIpp.HAC.reclamationPreservation' depends on axioms: [propext]", "'AIpp.HAC.rollbackConservation' does not depend on any axioms", "'AIpp.HAC.nonemptyWitness' does not depend on any axioms"]
        log=header+'\n'.join(lines)+'\n'
        a.audit(log)
        for bad in (log.replace('depends on axioms: [propext]','does not depend on any axioms'),log.replace('[propext]','[propext, Classical.choice]'),log.replace('[propext]','[sorryAx]'),log.replace('allocationPreservation','reclamationPreservation',1),log.replace('allocationPreservation','TEMP').replace('reclamationPreservation','allocationPreservation').replace('TEMP','reclamationPreservation')):
            with self.assertRaises(ValueError): a.audit(bad)
