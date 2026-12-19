"""Replay registered parser inputs and distinguish two nesting boundaries."""

import hashlib
import re
import runpy
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))
from atomic_gate import evaluate, load, unique

INVALID = [
    ("fn main(){", "10..10", "expected expression"),
    ("struct P{x:Int y:Int}", "15..16", "expected member separator"),
    ("enum E{}", "8..8", "expected enum variant"),
    ("fn f(x){}", "6..7", "unexpected token"),
    ("fn main(){let x=}", "16..17", "expected expression"),
    ("fn main(){a < b < c}", "16..17", "chained non-associative operator"),
    ("fn main(){let x=1 let y=2}", "18..21", "expected statement separator"),
    ("fn main(){let x=P{}}", "19..20", "expected record field"),
]


def rejection(span, reason):
    return 1, b"", f"<source>:{span}: PAR001: {reason}\n".encode()


def bindings(packet):
    gate = evaluate(packet)
    print("gate", gate["binding"], gate["exit_code"])
    assert gate["exit_code"] == 2 and gate["evidence_integrity_checked"]
    runtime = unique(load(ROOT / "conformance/RUNTIME_CASES.json"))
    expected = {}
    for test in ("invalid", "nesting_limit"):
        name = "fac_parser_" + test
        row = runtime[name]
        assert (row["criterion"], row["suite"], row["test"]) == ("NFR-019-A", "parser", test)
        expected["runtime:" + name] = "PASS"
    assert dict(gate["criteria_details"]["NFR-019-A"]["test_results"]) == expected
    assert not gate["criteria_details"]["NFR-019-B"]["test_results"]
    rust = (ROOT / "tests/parser.rs").read_text()
    body = rust.split("fn invalid()", 1)[1].split("]{assert!", 1)[0]
    assert re.findall(r'"([^"]*)"', body) == [case[0] for case in INVALID]
    assert 'format!("fn main(){{ {}1{} }}","(".repeat(200),")".repeat(200))' in rust.split("fn nesting_limit()", 1)[1]


def fixtures():
    for index, (source, span, reason) in enumerate(INVALID):
        yield f"invalid-{index}", source, rejection(span, reason), b""
    for depth in (0, 1, 62, 63, 200):
        source = "fn main(){ " + "(" * depth + "1" + ")" * depth + " }"
        error = rejection("73..74", "syntax nesting limit exceeded") if depth > 62 else None
        yield f"bare-{depth}", source, error, b""
    for depth in (61, 62):
        source = "fn main(){print(" + "(" * depth + "1" + ")" * depth + ")}\n"
        error = rejection("78..79", "expression nesting limit exceeded") if depth > 61 else None
        yield f"print-{depth}", source, error, b"1\n"


def controls():
    classify = runpy.run_path(str(ROOT / "evidence/p1-rss13-crash-oracles/replay.py"))["classify"]
    expected = rejection("10..10", "expected expression")
    emit = f"import sys; sys.stderr.buffer.write({expected[2]!r}); "
    # Even the correct diagnostic must not hide abnormal termination or stray output.
    for code, verdict in (
        ("sys.exit(1)", "MATCH"),
        ("sys.exit(0)", "ORACLE_MISMATCH"),
        ("print(1); sys.exit(1)", "ORACLE_MISMATCH"),
        ("sys.exit(101)", "UNEXPECTED_EXIT"),
        ("sys.stderr.write('ICE001: internal compiler panic\\n'); sys.exit(101)", "COMPILER_CRASH"),
        ("import signal; signal.raise_signal(signal.SIGTERM)", "SIGNAL"),
        ("import time; time.sleep(5)", "TIMEOUT"),
    ):
        actual = classify([sys.executable, "-c", emit + code], expected,
                          timeout=0.5 if verdict == "TIMEOUT" else 10)
        print("isolated", code, actual)
        assert actual == verdict


def main(binary, packet):
    print("binary_sha256", hashlib.sha256(binary.read_bytes()).hexdigest())
    bindings(packet)
    mismatches = []
    with TemporaryDirectory() as folder:
        path = Path(folder) / "case.aipp"
        for name, source, error, output in fixtures():
            path.write_bytes(source.encode("ascii"))
            for mode in ("check", "run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>")
                expected = error or (0, b"semantic OK\n" if mode == "check" else output, b"")
                print(name, mode, actual)
                if actual != expected:
                    mismatches.append((name, mode, actual))
    print("execution parity failures", mismatches)
    controls()
    if mismatches:
        raise SystemExit("FAIL: interpreter and MIR execution differ on bare expressions")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
