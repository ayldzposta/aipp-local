"""Separate CFA audit: pinned source, exact theorem names, axiom allowlist.
Exact per-theorem axiom baseline is pending first kernel execution.
"""
import hashlib, json, pathlib, re, sys
import ifa_audit
ROOT = pathlib.Path(__file__).resolve().parent
m = json.loads((ROOT/'cfa-manifest.json').read_text())
base = ifa_audit.manifest()
ifa_audit.sources(base)
src = (ROOT/'CFA.lean').read_bytes()
if hashlib.sha256(src).hexdigest() != m['sha256']:
    raise ValueError('CFA source mismatch')
if re.search(r'\b(sorry|admit|axiom|unsafe)\b', src.decode()):
    raise ValueError('forbidden proof construct')
if sys.argv[1] == 'emit':
    for name in base['files']: print((ROOT/name).read_text())
    print(src.decode())
    for name in m['theorems']: print('#print axioms '+name)
elif sys.argv[1] == 'audit':
    lines = pathlib.Path(sys.argv[2]).read_text().splitlines()
    if not lines or not re.fullmatch(r'Lean \(version '+re.escape(base['version'])+r', [^,]+, commit '+re.escape(base['commit'])+r', Release\)', lines[0]):
        raise ValueError('Lean version mismatch')
    seen = {}
    for line in lines[1:]:
        match = re.fullmatch(r"'([^']+)' (?:does not depend on any axioms|depends on axioms: \[([^\]]+)\])", line)
        if not match: raise ValueError('unexpected output: '+line)
        name, ax = match.groups()
        if name in seen: raise ValueError('duplicate theorem')
        seen[name] = [] if ax is None else sorted(ax.split(', '))
        if set(seen[name])-{'propext','Quot.sound','Classical.choice'}: raise ValueError('unapproved axiom')
    if set(seen) != set(m['theorems']): raise ValueError('CFA theorem inventory mismatch')
    expected = m['exact_axioms']
    if not isinstance(expected, dict):
        raise ValueError('exact axiom baseline missing')
    if set(expected) != set(m['theorems']):
        raise ValueError('exact axiom inventory mismatch')
    for name in m['theorems']:
        if seen[name] != sorted(expected[name]):
            raise ValueError('exact axiom mismatch: ' + name)
    print('CFA audit: 8 exact theorem names, pinned source and Lean, exact axiom sets PASS')
else: raise SystemExit('unknown command')
