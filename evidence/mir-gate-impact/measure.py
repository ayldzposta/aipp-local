"""Measure pinned gate prerequisites without changing source or acceptance rules."""
import ast
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "evidence/mir-expression-review"))
from verify import CANDIDATE, ENV, PARENT, export, require

GATE = "verify-local29725119.sh"
CALL = ("import importlib,sys; sys.path.insert(0,sys.argv[1]); "
        "importlib.import_module(sys.argv[2]).baseline()")


def plan(root):
    seen = set()
    for line_no, line in enumerate((root / GATE).read_text().splitlines(), 1):
        match = re.match(r"python3 ((?:conformance|formal)/[a-z0-9_]+\.py) ", line)
        if not match:
            continue
        path = Path(match[1])
        if path.name == "vih.py" and not line.startswith("python3 conformance/vih.py baseline "):
            continue
        if path in seen:
            continue
        seen.add(path)
        if path.name.endswith("_assessment.py"):
            args = [str(path)]
            if '"$E/' in line:
                args.append(str(Path("..") / (root.name + "-" + path.stem + ".json")))
            yield line_no, path, "assessment", args
        elif any(isinstance(item, ast.FunctionDef) and item.name == "baseline"
                 for item in ast.parse((root / path).read_text()).body):
            yield line_no, path, "baseline", ["-c", CALL, str(path.parent), path.stem]


def run(root, output):
    tasks = list(plan(root))
    counts = collections.Counter(item[2] for item in tasks)
    print(root.name, counts, flush=True)
    results = {}
    for line, path, kind, args in tasks:
        cmd = [sys.executable, "-B", *args]
        p = subprocess.run(cmd, cwd=root, env=ENV, capture_output=True, text=True, timeout=120)
        log = dict(command=cmd, exit=p.returncode, stdout=p.stdout, stderr=p.stderr,
                   gate_line=line, scope=kind)
        results[str(path)] = log
        print(root.name, path, kind, p.returncode, *p.stderr.splitlines()[-1:] if p.returncode else [], flush=True)
    (output / (root.name + ".json")).write_text(json.dumps(results, indent=2) + "\n")
    return results


def main(out):
    out.mkdir()
    with TemporaryDirectory(prefix="mir-impact-") as tmp:
        base, current = Path(tmp) / "parent", Path(tmp) / "candidate"
        export(PARENT, base)
        export(CANDIDATE, current)
        require((base / GATE).read_bytes() == (current / GATE).read_bytes(), "gate changed")
        for folder in ("audit-history", "conformance", "formal"):
            def inventory(root):
                return {p.relative_to(root): hashlib.sha256(p.read_bytes()).hexdigest()
                        for p in (root / folder).rglob("*") if p.is_file()}
            original = inventory(base)
            require(original == inventory(current), "historical input drift " + folder)
            print(folder, len(original), "identical", flush=True)
        before, after = run(base, out), run(current, out)
        require(before.keys() == after.keys(), "check inventory drift")
        rows = ["line\tscope\tmodule\tparent_exit\tcandidate_exit\tcandidate_diagnostic"]
        for name, row in after.items():
            diagnostic = row["stderr"].splitlines()[-1] if row["exit"] else ""
            rows.append("\t".join(map(str, [row["gate_line"], row["scope"], name,
                                              before[name]["exit"], row["exit"], diagnostic or "-"])))
        (out / "impact.tsv").write_text("\n".join(line.rstrip() for line in rows) + "\n")
        for group in (before, after):
            print(collections.Counter((x["scope"], x["exit"]) for x in group.values()))
        require(all(row["exit"] == 0 for row in before.values()), "parent check failed")
        return int(any(row["exit"] != 0 for row in after.values()))


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))
