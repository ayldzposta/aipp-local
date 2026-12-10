import unittest
import mcb_audit as m
class MCB(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw=b''.join(f'{n}\t{i}\t{i%(n+1)}\t{int(i==m.FUEL)}\n'.encode() for n in (0,2,10) for i in range(m.FUEL+1))
    def test_valid(self): self.assertEqual(len(m.validate(self.raw)),12)
    def test_missing(self):
        with self.assertRaises(ValueError): m.validate(self.raw.split(b'\n',1)[1])
    def test_early_reject(self):
        with self.assertRaises(ValueError): m.validate(self.raw.replace(b'0\t0\t0\t0',b'0\t0\t0\t1',1))
    def test_coordinated(self):
        with self.assertRaises(ValueError): m.validate(self.raw.replace(b'2\t1\t1\t0',b'2\t2\t2\t0',1))
