"""Check R1 candidate specialization behavior across local module boundaries."""

import hashlib
import json
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import inventory, unique


def run(command, expected=None):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=expected is not None, timeout=30)
    print(f"exit={result.returncode}", flush=True)
    if expected is None:
        result.check_returncode()
    else:
        print(f"stdout={result.stdout!r} stderr={result.stderr!r}", flush=True)
        assert (result.returncode, result.stdout, result.stderr) == expected


def project(cli, folder):
    left = folder / "left.aipp"
    right = folder / "right.aipp"
    entry = folder / "main.aipp"
    left.write_text("fn id[T](x:T)->T{print(1);return x}\n", encoding="ascii")
    right.write_text("fn id[T](x:T)->T{print(2);return x}\n", encoding="ascii")
    entry.write_text(
        "import left\nimport right\n"
        "fn main(){print(left.id(7));print(right.id(8));print(left.id(true));print(left.id(9))}\n",
        encoding="ascii",
    )
    modes = ("check-project", "run-project", "run-project-mir")
    runtime_output = b"1\n7\n2\n8\n1\ntrue\n1\n9\n"
    for mode, output in zip(modes, (b"project semantic OK\n", runtime_output, runtime_output)):
        run([cli, mode, entry], (0, output, b""))

    probe = folder / "probe"
    run([
        "rustc", "--edition=2021", Path(__file__).with_name("probe.rs"),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", probe,
    ])
    run([probe, folder])
    right.write_text("fn id[T](x:T)->T{return x+x}\n", encoding="ascii")
    entry.write_text("import left\nimport right\nfn main(){print(left.id(7))}\n", encoding="ascii")
    for mode in modes:
        run([cli, mode, entry], (1, b"", b"61..64: SEM003: invalid operator operands\n"))


def check_allocation(archive_path):
    rows = inventory()
    assert all(rows[key]["scope"] == "R1_CANDIDATE" for key in ("FR-005-A", "FR-005-B"))
    assert all(rows[key]["scope"] == "FUTURE_PROPOSED" and rows[key]["release"] == "R8"
               for key in ("FR-008-A", "FR-008-B"))
    assert "TYP-003" not in {row["parent"] for row in rows.values()}
    with ZipFile(archive_path) as archive:
        gate = json.loads(archive.read("aiplus-evidence-29725119/REQUIREMENT_STATUS.json"))
    assert not any(key.startswith("TYP-003") for key in gate["criteria_details"])
    assert unique(gate["blockers"])["R1-SCOPE"]["evaluated_status"] == "OPEN"
    print("FR-005-A/B=R1_CANDIDATE FR-008-A/B=R8_FUTURE_PROPOSED TYP-003_direct_criteria=0 R1-SCOPE=OPEN")


def main():
    run(["cargo", "build", "--locked", "--offline", "--lib", "--bin", "aiplus"])
    cli = Path("target/debug/aiplus").resolve()
    print(f"binary_sha256={hashlib.sha256(cli.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-typ003-project-") as folder:
        project(cli, Path(folder))
    check_allocation(Path(sys.argv[1]))


if __name__ == "__main__":
    main()
