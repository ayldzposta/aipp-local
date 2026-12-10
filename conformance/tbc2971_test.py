import unittest, tempfile, pathlib, json, copy, os, sys
from tbc2971 import validate,decode,sha,snapshot,locked_check,P
class T(unittest.TestCase):
 def test_grammar(self): self.assertTrue(validate(decode((P/'R1_GRAMMAR.json').read_bytes())))
 def test_bad_grammar(self):
  for node in [['ref','missing'],['star',['opt',['lit','x']]],['ref','program']]:
   g=decode((P/'R1_GRAMMAR.json').read_bytes());g['rules']['program']=node
   with self.assertRaises(ValueError):validate(g)
 def test_duplicate(self):
  with self.assertRaises(ValueError):decode(b'{"a":1,"a":2}')
 def test_lock(self):
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td);(p/'main.aipp').write_bytes(b'fn main(){}');(p/'util.aipp').write_bytes(b'fn f(){}');lock=json.dumps({'schema':1,'entry':'main.aipp','files':{n:sha((p/n).read_bytes()) for n in ('main.aipp','util.aipp')}}).encode();pin=sha(lock)
   self.assertEqual(len(snapshot(p,lock,'main.aipp',pin)),2)
   with self.assertRaises(ValueError):snapshot(p,lock,'main.aipp','0'*64)
   (p/'util.aipp').write_bytes(b'tampered')
   with self.assertRaises(ValueError):snapshot(p,lock,'main.aipp',pin)
   (p/'util.aipp').unlink()
   with self.assertRaises(OSError):snapshot(p,lock,'main.aipp',pin)
   (p/'util.aipp').symlink_to(p/'main.aipp')
   with self.assertRaises(OSError):snapshot(p,lock,'main.aipp',pin)
if __name__=='__main__':unittest.main()
