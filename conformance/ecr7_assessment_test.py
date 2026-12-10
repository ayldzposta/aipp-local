import copy,json,unittest
import ecr7_assessment as e
class ECR7(unittest.TestCase):
    def test_scope_mutations(self):
        c=e.ROOT/'conformance'; m=json.loads((c/'ECR7_2972577.json').read_text()); old=json.loads((c/'ECR6_2972570.json').read_text()); e.scope(m,old)
        for key,value in [('gaps_closed',1),('production_approval','APPROVED'),('independent_approval',True),('axiom_free',97),('normative_promotion',1)]:
            bad=copy.deepcopy(m); bad[key]=value
            with self.assertRaises(ValueError): e.scope(bad,old)
        bad=copy.deepcopy(m); bad['proof_obligations'][0]['production_closed']=True
        with self.assertRaises(ValueError): e.scope(bad,old)
