import pathlib, tempfile, unittest
from source_inventory import source_hashes, validate_source_hashes
class Inventory(unittest.TestCase):
    def test_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp)
            for name in ('Cargo.toml','Cargo.lock','verify.sh','verify-local297255.sh'):
                (p/name).write_text(name)
            old=source_hashes(p)
            (p/'verify-local2972551.sh').write_text('new')
            with self.assertRaisesRegex(ValueError,'manifest incomplete'): validate_source_hashes(p,old)
            current=source_hashes(p); validate_source_hashes(p,current)
            with self.assertRaisesRegex(ValueError,'manifest incomplete'): validate_source_hashes(p,dict(current,unexpected='x'))
            (p/'Cargo.lock').write_text('changed')
            with self.assertRaisesRegex(ValueError,'hash mismatch'): validate_source_hashes(p,current)
    def test_missing_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError): source_hashes(pathlib.Path(tmp))
    def test_real_inventory(self):
        p=pathlib.Path(__file__).resolve().parents[1]
        h=source_hashes(p); self.assertIn('verify-local2972551.sh',h); validate_source_hashes(p,h)
if __name__=='__main__': unittest.main()
