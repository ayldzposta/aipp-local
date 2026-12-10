"""Strict baseline audit; not a proof checker or external attestation."""
import hashlib, json, pathlib, re, sys
ROOT = pathlib.Path(__file__).resolve().parent

def manifest():
    return json.loads((ROOT/'ifa-manifest.json').read_text())

def sources(m):
    if (ROOT/'lean-toolchain').read_text().strip() != 'leanprover/lean4:v'+m['version']:
        raise ValueError('toolchain mismatch')
    for name, digest in m['files'].items():
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=digest:
            raise ValueError('formal source mismatch: '+name)

def audit(s,m):
    lines=s.splitlines()
    if not lines or not re.fullmatch(r'Lean \(version '+re.escape(m['version'])+r', [^,]+, commit '+re.escape(m['commit'])+r', Release\)',lines[0]):
        raise ValueError('Lean version/commit mismatch')
    seen={}
    for line in lines[1:]:
        match=re.fullmatch(r"'([^']+)' (?:does not depend on any axioms|depends on axioms: \[([^\]]+)\])",line)
        if not match: raise ValueError('unexpected output: '+line)
        name, ax=match.groups()
        if name in seen: raise ValueError('duplicate theorem: '+name)
        axioms=[] if ax is None else sorted(ax.split(', '))
        if set(axioms)-{'propext','Quot.sound','Classical.choice'}: raise ValueError('unapproved axiom')
        seen[name]=axioms
    if len(seen)!=54 or seen!=m['theorems']: raise ValueError('theorem/axiom inventory mismatch')

if __name__=='__main__':
    m=manifest(); sources(m)
    if sys.argv[1]=='emit':
        for name in m['files']: print((ROOT/name).read_text())
        for name in m['theorems']: print('#print axioms '+name)
    elif sys.argv[1]=='audit':
        audit(pathlib.Path(sys.argv[2]).read_text(),m)
        print('IFA audit: 54 exact theorem names, pinned Lean, exact axiom sets, source hashes PASS')
    else: raise SystemExit('unknown command')
