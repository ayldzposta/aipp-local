import unittest,copy
import kdg_audit as k
class KDG(unittest.TestCase):
    def setUp(self):
        self.nodes=k.parse('KDG\tT\ttheorem\tD\nKDG\tD\tdefinition\tA\nKDG\tA\taxiom\t\n')
        self.expected={'T':['A']}
    def test_valid(self): self.assertEqual(k.validate(self.nodes,self.expected)['roots']['T']['axioms'],['A'])
    def test_inventory(self): self.assertEqual(sum(map(len,k.inventory().values())),187)
    def test_missing_node(self):
        del self.nodes['D']
        with self.assertRaises(ValueError): k.validate(self.nodes,self.expected)
    def test_hidden_axiom(self):
        self.nodes['D']['deps']=[]
        with self.assertRaises(ValueError): k.validate(self.nodes,self.expected)
    def test_unknown_kind(self):
        with self.assertRaises(ValueError): k.parse('KDG\tT\tunknown\t\n')
    def test_duplicate(self):
        with self.assertRaises(ValueError): k.parse('KDG\tT\ttheorem\t\nKDG\tT\ttheorem\t\n')
    def test_coordinated(self):
        fresh=k.canonical(k.validate(self.nodes,self.expected)); altered=copy.deepcopy(self.nodes); altered['T']['deps']=['A']; del altered['D']
        with self.assertRaises(ValueError): k.compare(k.canonical(k.validate(altered,self.expected)),fresh)
    def test_forged_edge(self):
        self.nodes['T']['deps'].append('X')
        with self.assertRaises(ValueError): k.validate(self.nodes,self.expected)
