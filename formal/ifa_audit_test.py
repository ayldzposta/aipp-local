import unittest
from ifa_audit import audit, manifest, sources
class AuditTests(unittest.TestCase):
    def setUp(self):
        self.m=manifest()
        self.lines=['Lean (version 4.19.0, x86_64-unknown-linux-gnu, commit 6caaee842e94, Release)']
        for n,a in self.m['theorems'].items():
            self.lines.append("'"+n+"' "+('depends on axioms: ['+', '.join(a)+']' if a else 'does not depend on any axioms'))
    def check(self): audit('\n'.join(self.lines),self.m)
    def test_valid(self): self.check(); sources(self.m)
    def test_version(self): self.lines[0]=self.lines[0].replace('4.19.0','4.20.0'); self.reject()
    def test_commit(self): self.lines[0]=self.lines[0].replace('6caaee842e94','bad'); self.reject()
    def test_missing(self): self.lines.pop(); self.reject()
    def test_duplicate(self): self.lines[-1]=self.lines[1]; self.reject()
    def test_unknown(self): self.lines[1]=self.lines[1].replace('fallbackIncludes','fake'); self.reject()
    def test_sorry(self): self.lines[1]="'AIpp.FSS.fallbackIncludes' depends on axioms: [sorryAx]"; self.reject()
    def test_warning(self): self.lines.append('warning: admitted proof'); self.reject()
    def test_axiom_change(self): self.lines[1]="'AIpp.FSS.fallbackIncludes' depends on axioms: [propext]"; self.reject()
    def reject(self):
        with self.assertRaises(ValueError): self.check()
