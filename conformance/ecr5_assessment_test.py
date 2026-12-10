import copy,json,unittest,zipfile
from ecr5_assessment import ROOT,validate,run
class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.r=json.loads((ROOT/'conformance/ECR5_2972564.json').read_text());self.old=json.loads((ROOT/'conformance/ECR4_2972557.json').read_text())
        with zipfile.ZipFile(ROOT/'evidence-v0.1.29.7.2.5.63-uploaded/evidence.zip') as z:self.atomic=json.loads(z.read('aiplus-evidence-2972563/REQUIREMENT_STATUS.json'))
    def test_valid(self):validate(self.r,self.old,self.atomic)
    def test_replay(self):run()
    def test_promotion(self):
        for k,v in [('complete',True),('normative_promotion',1),('independent_approval',True),('production_correspondence','CLOSED')]:
            r=copy.deepcopy(self.r);r[k]=v
            with self.assertRaises(ValueError):validate(r,self.old,self.atomic)
    def test_gap(self):
        self.r['gaps'][0]['status']='CLOSED'
        with self.assertRaises(ValueError):validate(self.r,self.old,self.atomic)
    def test_po(self):
        self.r['proof_obligations'][0]['production_closed']=True
        with self.assertRaises(ValueError):validate(self.r,self.old,self.atomic)
    def test_missing(self):
        self.r['gaps'].pop()
        with self.assertRaises(ValueError):validate(self.r,self.old,self.atomic)
    def test_atomic(self):
        self.r['counts']['PASS']=1
        with self.assertRaises(ValueError):validate(self.r,self.old,self.atomic)
    def test_approval(self):
        self.r['ecr5_requirements'][15]['status']='PASS'
        with self.assertRaises(ValueError):validate(self.r,self.old,self.atomic)
