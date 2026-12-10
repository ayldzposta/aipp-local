import unittest, tempfile
from pathlib import Path
from unittest.mock import patch
from types import SimpleNamespace
import prc2_extended_audit as e
class PRC2(unittest.TestCase):
 def test_binding(self): e.baseline();e.binding()
 def test_extended(self):
  lines=e.public_records()
  for i,ns,names in [(76,'CRE',e.e.previous.p.PRIVATE),(103,'URC',e.e.previous.PRIVATE),(122,'UDC',e.e.PRIVATE)]:
   lines[i:i]=[f"'_private._stdin.0.AIpp.{ns}.{n}' does not depend on any axioms" for n in names]
  e.audit('\n'.join(lines))
  for bad in [lines[:-1],lines+['extra'],lines[:145]+[lines[146],lines[145]]+lines[147:],lines[:156]+[lines[-1].replace('does not depend on any axioms','depends on axioms: [propext]')]]:
   with self.assertRaises(ValueError):e.audit('\n'.join(bad))
 def test_replay_mutations(self):
  rows=[f'u8\t{n}\t{n}' for n in range(256)]+[f'i64\t{n}\t{n}' for n in list(range(4198))+[9999,10000,9223372036854775806,9223372036854775807]]
  def check(rust,lean):
   def output(cmd,**kw):
    if cmd[0]=='lean':return 'Lean 4.19.0 6caaee842e94'
    if cmd[0]=='rustc':return 'rustc 1.75.0 test'
    return '\n'.join(rust)
   def run(cmd,**kw):return SimpleNamespace(returncode=0,stderr='',stdout='\n'.join(e.public_records()+lean))
   with tempfile.TemporaryDirectory() as t, patch.object(e.a,'baseline'),patch.object(e.a.subprocess,'check_output',side_effect=output),patch.object(e.a.subprocess,'run',side_effect=run),patch('builtins.print'):
    e.a.run(str(Path(t)/'review.json'))
  check(rows,rows)
  mutations=[rows[:-1],rows+['extra'],rows[:1]+rows[:1]+rows[2:], [rows[1],rows[0]]+rows[2:],rows[:1]+['u8\t1\t01']+rows[2:],rows[:-1]+['i64\t9223372036854775805\t9223372036854775805']]
  for bad in mutations:
   for rust,lean in [(bad,rows),(rows,bad),(bad,bad)]:
    with self.subTest(size=len(bad)),self.assertRaises(ValueError):check(rust,lean)
