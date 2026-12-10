"""Replay P1 candidate controls against the existing product entry points."""
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path.cwd()
BINARY = ROOT / "target/debug/aiplus"
LIBRARY = ROOT / "target/debug/libaiplus.rlib"
EVIDENCE = ROOT / "evidence/p1-api-scope-controls"
CASES = (
    ("LIB-006", "length-context-empty", "let x:List[Int]=[];print(length(x))", 0, "0\n", []),
    ("LIB-006", "length-string-rejected", 'print(length("é"))', 1, "", ["SEM003"]),
    ("LIB-007", "byte-length-empty", 'print(byte_length(""))', 0, "0\n", []),
    ("LIB-007", "byte-length-mixed", 'print(byte_length("aé🙂"))', 0, "7\n", []),
    ("LIB-007", "byte-length-int-rejected", "print(byte_length(1))", 1, "", ["SEM003"]),
    ("LIB-008", "abs-zero", "print(abs(0))", 0, "0\n", []),
    ("LIB-008", "abs-string-rejected", 'print(abs("1"))', 1, "", ["SEM003"]),
    ("LIB-008", "abs-int-min-overflow", "let x = 0 - 9223372036854775807 - 1; print(abs(x))", 1, "", ["RUN002"]),
    ("NUM-001-01", "decimal-add-even-tie", f"print(1.{'0' * 32}2d+5e-34d)", 0, f"1.{'0' * 32}2\n", []),
    ("NUM-001-01", "decimal-add-odd-tie", f"print(1.{'0' * 32}3d+5e-34d)", 0, f"1.{'0' * 32}4\n", []),
    ("NUM-001-02", "decimal-smallest-subnormal", "print(1e-6176d)", 0, "1e-6176\n", []),
    ("NUM-001-03", "decimal-half-min-rounds-even-zero", "print(1e-6176d/2d)", 0, "0\n", []),
    ("NUM-001-03", "decimal-division-zero", "print(1.25d / 0d)", 1, "", ["RUN002"]),
    ("NUM-001-03", "decimal-overflow", "print(1e6144d*10d)", 1, "", ["RUN002"]),
    ("NUM-001-04", "decimal-int-conversion", "print(0.1d*9223372036854775807)", 0, "922337203685477580.7\n", []),
    ("NUM-001-04", "decimal-float-rejected", "let value:Decimal=1.5", 1, "", ["SEM003"]),
    ("CON-001-01", "undefined-worker", "worker()", 1, "", ["SEM001"]),
    ("CON-001-01", "undefined-send", "send(1)", 1, "", ["SEM001"]),
)
USER_FUNCTION = "fn worker(){print(1)}\nfn send(x:Int){print(x)}\nfn main(){worker();send(2)}"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def observe(folder, source, criterion, name, code, stdout, diagnostics):
    (folder / "case.aipp").write_text(source, encoding="utf-8")
    expected = dict(exit_code=code, stdout=stdout, diagnostics=diagnostics)
    for mode in ("run", "run-mir"):
        result = subprocess.run(
            [BINARY, mode, "case.aipp"], cwd=folder, env={"LC_ALL": "C"},
            capture_output=True, text=True, timeout=10,
        )
        observed = dict(
            exit_code=result.returncode, stdout=result.stdout,
            diagnostics=re.findall(r"\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b", result.stderr),
        )
        matched = observed == expected and (bool(diagnostics) or not result.stderr)
        yield dict(criterion=criterion, case=name, source=source, mode=mode,
                   expected=expected, observed=observed, stderr=result.stderr, matched=matched)


def main():
    provenance = json.loads((ROOT / "evidence/p1-api-observations/observations.json").read_text())
    assert digest(BINARY) == provenance["binary_sha256"]
    rows = []
    with tempfile.TemporaryDirectory(prefix="aipp-p1-controls-") as temporary:
        folder = Path(temporary)
        sink = folder / "print_writer"
        subprocess.run(
            ["rustc", "--edition=2021", EVIDENCE / "print_writer.rs",
             "--extern", f"aiplus={LIBRARY}", "-L", f"dependency={LIBRARY.parent / 'deps'}", "-o", sink],
            check=True,
        )
        result = subprocess.run([sink], capture_output=True, text=True, timeout=10)
        writer = dict(exit_code=result.returncode, stdout=result.stdout, stderr=result.stderr)
        for criterion, name, body, code, stdout, diagnostics in CASES:
            rows.extend(observe(folder, f"fn main(){{{body}}}", criterion, name, code, stdout, diagnostics))
        rows.extend(observe(folder, USER_FUNCTION, "CON-001-01", "local-worker-and-send", 0, "1\n2\n", []))
    record = dict(binary_sha256=digest(BINARY), library_sha256=digest(LIBRARY),
                  observations=rows, writer_control=writer)
    print(json.dumps(record, indent=2, ensure_ascii=False))
    return int(not (result.returncode == 0 and not result.stderr and all(row["matched"] for row in rows)))


if __name__ == "__main__":
    raise SystemExit(main())
