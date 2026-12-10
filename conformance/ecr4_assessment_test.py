import copy,json,unittest,zipfile
from ecr4_assessment import ROOT,validate,run
class Assessment(unittest.TestCase):
    def setUp(self):
        self.r=json.loads((ROOT/'conformance/ECR4_2972557.json').read_text()); self.old=json.loads((ROOT/'docs/ECR3_2972549.json').read_text()); self.m=json.loads((ROOT/'formal/ifa-manifest.json').read_text())
        with zipfile.ZipFile(ROOT/'evidence-v0.1.29.7.2.5.56-uploaded/evidence.zip') as z: self.a=json.loads(z.read('aiplus-evidence-2972556/REQUIREMENT_STATUS.json'))
    def check(self): validate(self.r,self.old,self.m,self.a)
    def test_valid(self): self.check()
    def test_inventory(self): run()
    def test_promotion(self):
        self.r['complete']=True
        with self.assertRaises(ValueError): self.check()
    def test_gap(self):
        self.r['gaps'][0]['status']='CLOSED'
        with self.assertRaises(ValueError): self.check()
    def test_missing(self):
        self.r['gaps'].pop()
        with self.assertRaises(ValueError): self.check()
    def test_proof(self):
        self.r['proof_obligations'][0]['production_closed']=True
        with self.assertRaises(ValueError): self.check()
    def test_theorem(self):
        self.r['theorems'].pop(next(iter(self.r['theorems'])))
        with self.assertRaises(ValueError): self.check()
    def test_requirement(self):
        self.r['requirements']['FR-035-A']['evidence_ready']=True
        with self.assertRaises(ValueError): self.check()
    def test_blocker(self):
        self.r['blockers']=[]
        with self.assertRaises(ValueError): self.check()
    def test_counts(self):
        self.r['counts']['PASS']=1
        with self.assertRaises(ValueError): self.check()
