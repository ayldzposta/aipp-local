"""Deterministic independent candidate oracle; run from project root."""
from decimal import Context,Decimal,ROUND_HALF_EVEN,localcontext,DecimalException
import random,pathlib
r=random.Random(293); ctx=Context(prec=34,Emin=-6143,Emax=6144,rounding=ROUND_HALF_EVEN,clamp=1)
rows=[]
for i in range(480):
 a=Decimal(f'{r.randrange(1,10**18)}e{r.randrange(-100,101)}'); b=Decimal(f'{r.randrange(1,10**18)}e{r.randrange(-100,101)}');op='+-*/'[i%4]
 with localcontext(ctx):
  try: v={'+':lambda:a+b,'-':lambda:a-b,'*':lambda:a*b,'/':lambda:a/b}[op](); expected=str(v)+'d'
  except DecimalException: expected='ERROR'
 rows.append('\t'.join([str(a)+'d',op,str(b)+'d',expected]))
pathlib.Path('tests/frc_decimal_reference.tsv').write_text('\n'.join(rows)+'\n')
