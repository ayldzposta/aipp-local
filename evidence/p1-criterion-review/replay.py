"""Pair existing rejection fixtures with scoped valid controls for review."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import re
import subprocess

ROOT = Path.cwd()
BINARY = ROOT / "target/release/aiplus"
OUTPUT = ROOT / "evidence/p1-criterion-review"
CONTROLS = (
    ("missing_brace", "fn main() {\n print(\"ok\")\n}\n"),
    ("field_separator", "struct P { x: Int, y: Int }\nfn main() {}\n"),
    ("type_bad", "fn main() {\n let x: Int = 1\n}\n"),
    ("infer_none", "fn main() {\n let x: Int? = none\n}\n"),
    ("let_reassign", "fn main() {\n var x = 1\n x = 2\n}\n"),
    ("frc_invalid_utf8", 'fn main(){print("é")}'),
    ("enum_bad", "enum E { A, B(Int) }\nfn main() {\n let e = E.B(1)\n}\n"),
)


def run(directory, filename, source, mode):
    (directory / filename).write_bytes(source)
    result = subprocess.run(
        [str(BINARY), mode, filename], cwd=directory,
        env={"LC_ALL": "C"}, capture_output=True, text=True, timeout=10,
    )
    return dict(
        exit_code=result.returncode, stdout=result.stdout, stderr=result.stderr,
        diagnostic=re.findall(r"\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b", result.stderr),
        source_hex=source.hex(),
    )


def check_pair(directory, source, control, mode, diagnostic, success_output):
    rejected = run(directory, "case.aipp", source, mode)
    accepted = run(directory, "case.aipp", control, mode)
    assert (rejected["exit_code"], rejected["stdout"], rejected["diagnostic"]) == (1, "", [diagnostic]), rejected
    assert (accepted["exit_code"], accepted["stdout"], accepted["stderr"]) == (0, success_output, ""), accepted
    return dict(mode=mode, rejection=rejected, positive_control=accepted)


def main():
    pin = sha256(BINARY.read_bytes()).hexdigest()
    unified = json.loads((ROOT / "evidence/p1-unified-functional-replay/candidate-observations.json").read_text())
    assert pin == unified["binary_sha256"]
    source = {r["id"]: r for r in json.loads((ROOT / "conformance/source_manifest.json").read_text())}
    cases = {r["id"]: r for r in json.loads((ROOT / "conformance/differential.json").read_text())}
    comparisons = []
    with TemporaryDirectory(prefix="aipp-p1-criterion-") as temporary:
        directory = Path(temporary)
        for identifier, control in CONTROLS:
            case = source[identifier]
            raw = (ROOT / "conformance" / case["path"]).read_bytes()
            paired = check_pair(directory, raw, control.encode(), "check", case["diagnostic"], "semantic OK\n")
            comparisons.append(dict(case=identifier, criterion=case["requirement"], **paired))
        wrong = cases["frc_wrong_arg"]
        right = 'fn f(x:Int){}\nfn main(){f(1)}'
        for mode in ("run", "run-mir"):
            paired = check_pair(directory, wrong["source"].encode(), right.encode(), mode, wrong["diagnostic"], "")
            comparisons.append(dict(case=wrong["id"], criterion="FR-005-B", **paired))
    records = dict(
        kind="REVIEW_CANDIDATE", binary_sha256=pin, execution_pair_count=len(comparisons),
        registered_links_changed=0, comparisons=comparisons,
    )
    (OUTPUT / "paired-observations.json").write_text(json.dumps(records, indent=2) + "\n")
    for pair in comparisons:
        print(pair["case"], pair["mode"], pair["rejection"]["stderr"].rstrip(), "positive control exit 0")
    print("P1_CRITERION_PAIR_REPLAY_EXIT_CODE=0")


if __name__ == "__main__":
    main()
