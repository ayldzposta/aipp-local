"""Fresh candidate replay using the unchanged PRP comparison functions."""
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "formal"))
import prp_extended_audit as prp


def require(ok, label):
    if not ok:
        raise ValueError(label)


def compare(folder):
    lines = (folder / "lean.txt").read_text().splitlines()
    records, values = lines[:169], lines[169:]
    prp.audit("\n".join(records))
    require([line for line in records if line.startswith("'AIpp.")] == prp.public_records(),
            "public record mismatch")
    for name in ("production", "discard"):
        prp.a.compare((folder / (name + ".tsv")).read_text().splitlines(), values)
    expected = ["u8\t" + line for line in values[:256]] + ["i64\t" + line for line in values]
    require(len(expected) == len(set(expected)) == 4458, "historical input coverage")
    require((folder / "history.tsv").read_text().splitlines() == expected, "PRC2 rows")


def generate(folder):
    require(len(prp.binding()) == 15, "PRP Phase A")
    prp.p.binding()
    version = subprocess.check_output(["lean", "--version"], text=True)
    require("4.19.0" in version and "6caaee842e94" in version, "Lean version")
    source = "\n".join((ROOT / path).read_text() for path in prp.a.SOURCES)
    udc = prp.p.e
    for ns, names in (("CRE", udc.previous.p.PRIVATE),
                      ("URC", udc.previous.PRIVATE), ("UDC", udc.PRIVATE)):
        marker = "end AIpp." + ns
        require(source.count(marker) == 1, "namespace " + ns)
        source = source.replace(marker, "\n".join("#print axioms " + n for n in names)
                                + "\n" + marker, 1)
    source += r"""
def main : IO Unit := do
 let values : List Nat := List.range 4198 ++ [9999,10000,9223372036854775806,9223372036854775807]
 for n in values do
   IO.println (toString n ++ "\t" ++ (AIpp.PRC2.model n).asString)
"""
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "PRP.lean"
        path.write_text(source)
        with (folder / "lean.txt").open("x") as out:
            result = subprocess.run(["lean", "--run", path], stdout=out,
                                    stderr=subprocess.PIPE, text=True, timeout=600)
        print("Lean exit", result.returncode, result.stderr)
        require(result.returncode == 0 and not result.stderr, "Lean execution")
        probe = Path(temp) / "historical"
        subprocess.run(["rustc", "--edition=2021", ROOT / "formal/prc2/probe.rs",
                        "-o", probe], check=True)
        with (folder / "history.tsv").open("x") as out:
            subprocess.run([probe], stdout=out, check=True)


if __name__ == "__main__":
    generate(Path(sys.argv[1]))
