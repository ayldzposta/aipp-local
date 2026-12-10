import copy,json,unittest,zipfile
from ecr6_assessment import ROOT,scope,formal_inventory,mode_count,run
class Review(unittest.TestCase):
    def test_scope_mutations(self):
        m=json.loads((ROOT/'conformance/ECR6_2972570.json').read_text()); old=json.loads((ROOT/'conformance/ECR5_2972564.json').read_text()); scope(m,old)
        for key,value in [('complete',True),('production_approval','PASS'),('gaps_closed',1),('normative_promotion',1),('independent_approval',True),('formal',89)]:
            with self.subTest(key=key),self.assertRaises(ValueError): scope(dict(m,**{key:value}),old)
        for key in ('gaps','proof_obligations','requirements','blockers'):
            x=copy.deepcopy(m);x[key].pop()
            with self.subTest(key=key),self.assertRaises(ValueError): scope(x,old)
    def test_replay(self): run()
    def test_log_mutations(self):
        with zipfile.ZipFile(ROOT/'audit-history/aiplus-evidence-2972569.zip') as z:
            raw=z.read('msrv-default.txt');mode_count(raw)
            for bad in (b'',raw.replace(b'0 failed',b'1 failed',1),raw+raw):
                with self.assertRaises(ValueError): mode_count(bad)
            class Mutated:
                def read(self,n):
                    b=z.read(n)
                    return b.replace(b'does not depend on any axioms',b'depends on axioms: [propext]',1) if n=='flp-lean.log' else b
            with self.assertRaises(ValueError): formal_inventory(Mutated(),ROOT)
