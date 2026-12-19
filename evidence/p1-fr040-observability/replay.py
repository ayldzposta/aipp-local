"""Distinguish open failure, closed read and successful read in both CLI modes."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CONF = Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONF))
from atomic_gate import evaluate, load, unique


def main(binary, packet):
    print("binary_sha256", hashlib.sha256(binary.read_bytes()).hexdigest())
    gate = evaluate(packet)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print("binding", gate["binding"], "exit", gate["exit_code"])
    fixtures = unique(load(CONF / "differential.json"))
    modes = ("run", "run-mir")
    cases = {}
    for key, name, output in (("FR-040-A", "file_alias", b"true\n"),
                              ("FR-040-B", "file_closed_read", b"42\n")):
        observed = dict(gate["criteria_details"][key]["test_results"])
        assert observed == {f"differential:{name}:{mode}": "PASS" for mode in modes}
        cases[name] = fixtures[name]["source"], (0, output, b"")

    original = cases["file_closed_read"][0]
    cases["missing"] = original.replace("Cargo.toml", "missing"), (0, b"42\n", b"")
    marked = original.replace("file_close(h);", "let a=h;print(file_closed(h));file_close(a);print(file_closed(h));")
    cases["marked-closed"] = marked, (0, b"false\ntrue\n42\n", b"")
    cases["marked-missing"] = marked.replace("Cargo.toml", "missing"), (0, b"42\n", b"")
    cases["marked-live"] = marked.replace("file_close(a);", ""), (0, b"false\nfalse\nfixture\n42\n", b"")

    functions = ('fn f()->Result[String,String]{let h=file_open("p")?;file_close(h);return file_read(h)}\n'
                 'fn g()->Result[String,String]{return Err("resource closed")}\n')
    for expr, span, message in (("f()", "158..168", "unsupported builtin value type"),
                                ("f()==g()", "164..172", "invalid operator operands")):
        cases[expr] = functions + "fn main(){print(" + expr + ")}", (
            1, b"", f"<source>:{span}: SEM003: {message}\n".encode())

    with TemporaryDirectory() as directory:
        root = Path(directory)
        for name in ("p", "Cargo.toml"):
            (root / name).write_bytes(b"fixture")
        source = root / "case.aipp"
        for name, (program, expected) in cases.items():
            source.write_text(program + "\n", encoding="ascii")
            for mode in modes:
                result = subprocess.run([binary, "--allow-read", root, mode, source],
                                        cwd=root, capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr.replace(bytes(source), b"<source>")
                print(name, mode, actual)
                assert actual == expected, (name, expected, actual)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
