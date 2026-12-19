"""Full Gate v2 for the MIR statement candidate. G4 never grants G5 approval."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory, gettempdir

ROOT = Path(__file__).resolve().parents[1]
E = ROOT / "evidence"
sys.path[:0] = [str(ROOT / "conformance"), str(E / "mir-gate-impact"),
                str(E / "mir-expression-review")]
import measure
import verify
import gate_lean
from source_inventory import source_hashes
from verify import require

PY = sys.executable
HISTORY = E / "p1-full-gate.fMvNkx7g/aiplus-evidence-29725119"
PROFILE = E / "mir-expression-candidate"
MODES = ("default", "arena", "reserve", "all_dead", "combined")
CANDIDATE = "2d5771e6cc8fff3611d257cdf75eeb9f726fcc0c"
MIR = "src/mir.rs"
TEST = "tests/mir_expression_statements.rs"


def read(path):
    return json.loads(path.read_text())


def write(path, obj):
    path.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=ROOT, text=True).strip()


def inventory(tree):
    files = {}
    for p in tree.rglob("*"):
        require(not p.is_symlink(), "symlink in evidence")
        if p.is_file() and p != tree / "manifest.json":
            files[p.relative_to(tree).as_posix()] = sha(p)
    return files


def delta(old, new):
    require(len(old) == 852 and len(new) == 853, "inventory size")
    require(new.keys() - old.keys() == {TEST} and not old.keys() - new.keys(), "file delta")
    require({k for k in old if old[k] != new[k]} == {MIR}, "unexpected source delta")


TAC_SOURCE = "src/semantic_correspondence.rs"
GRAPH_TEST = "tests/tac_graph.rs"
TAC_TEST = "tests/tac_prior_transfer.rs"
OLD_TAC = "7103bcb41d528b01ab7449d79286d3123b2ca089123f2229afe0fd29c2ef04a0"
NEW_TAC = "e02eb300f8a1019531e9ac5b8c77337afcda71b6dc712c0752477ee60deee400"
TAC_CASES = {(TAC_TEST, name) for name in (
    "inner_panic", "inner_late", "inner_double", "claimed_empty_cannot_hide_overwrite")}
TAC_CASES.add((GRAPH_TEST, "nested_exceptional_transfers"))
TEST_COUNT = 785 + len(TAC_CASES)


def candidate_sources():
    original = read(PROFILE / "gate/report.json")["source_sha256"]
    delta(read(HISTORY / "gate/report.json")["source_sha256"], original)
    require(original[TAC_SOURCE] == OLD_TAC and TAC_TEST not in original and GRAPH_TEST not in original, "TAC baseline")
    return {**original, TAC_SOURCE: NEW_TAC,
            GRAPH_TEST: "2abf587512e10846b60e4297cffc4813d1b88cc528dc3a8a3dcf8ef01d9fbaff",
            TAC_TEST: "eaf27e7b3abf4d27bd3008a93eca9895249b2a9cee78db63efbb44676c21816d"}


def expected_review(filename):
    review = read(E / "mir-gate-impact/fresh" / filename)
    if filename == "mcb_ecfr-review.json":
        require(review["sources"][TAC_SOURCE] == OLD_TAC, "ECFR baseline")
        review["sources"][TAC_SOURCE] = NEW_TAC
    return review


def test_ids(text, count=785):
    suite = None
    results = []
    for line in text.splitlines():
        match = re.match(r"\s*Running (?:unittests )?(\S+\.rs) ", line)
        if match:
            suite = match[1]
        if line.startswith("test result:"):
            require(re.fullmatch(r"test result: ok\. \d+ passed; 0 failed; 0 ignored; .*", line),
                    "incomplete test suite")
        case = re.fullmatch(r"test (.+) \.\.\. ok", line)
        if case:
            require(suite is not None, "test without suite")
            results.append((suite, case[1]))
    require(len(results) == len(set(results)) == count, "test identity count")
    return set(results)


def check_status(status):
    require(status["gate"] == "APPROVAL BLOCKED" and status["exit_code"] == 2
            and status["evidence_integrity_checked"] is True, "approval boundary")
    require(len(status["blockers"]) == 10 and all(b["evaluated_status"] == "OPEN"
            for b in status["blockers"]), "unexpected blocker change")


def check_inputs():
    require(not git("status", "--porcelain", "--untracked-files=normal"), "working tree not clean")
    git("merge-base", "--is-ancestor", CANDIDATE, "HEAD")
    changes = git("diff", "--name-only", CANDIDATE, "HEAD").splitlines()
    require(all(p.startswith(("scripts/", "docs/", "evidence/full-gate-v2/"))
                or p in (TAC_SOURCE, TAC_TEST, GRAPH_TEST, "PROJECT_NOW.MD", "FINAL_ROADMAP.md") for p in changes),
            "unprofiled candidate changes")
    for folder, pin in verify.PINS.items():
        verify.verify_packet(ROOT / folder, pin)
    current = source_hashes(ROOT)
    require(current == candidate_sources(), "candidate drift")
    return current


class Gate:
    def __init__(self, out):
        self.out = out
        self.steps = {}

    def run(self, name, *args, cwd=ROOT, expected=0, env=None):
        print("running", name, flush=True)
        with (self.out / (name + ".log")).open("xb") as log:
            p = subprocess.run(args, cwd=cwd, stdout=log, stderr=subprocess.STDOUT,
                               env=env, timeout=3600)
        self.steps[name] = dict(command=list(map(str, args)), exit=p.returncode)
        print(name, "exit", p.returncode, flush=True)
        require(p.returncode == expected, f"{name} exit {p.returncode}")
        return p.returncode

    def history(self, base, archive):
        verify.export(verify.PARENT, base)
        self.run("historical-packet", PY, "evidence/p1-portable-full-gate/check.py",
                 "--accepted-archive", archive, cwd=base)
        self.run("historical-prp", PY, "-m", "unittest", "discover", "-s", "formal",
                 "-p", "prp*_test.py", cwd=base)
        expected = read(E / "mir-gate-impact/results/parent.json")
        checks = measure.run(base, self.out)
        require(len(checks) == 58 and checks.keys() == expected.keys(), "history coverage")
        require(all(row["exit"] == 0 for row in checks.values()), "history failure")
        require(source_hashes(base) == read(HISTORY / "gate/report.json")["source_sha256"],
                "historical source mismatch")

    def candidate(self):
        out = self.out
        self.run("cargo-check", "cargo", "check", "--locked", "--offline")
        self.run("matrix", "bash", PROFILE / "matrix.sh", out)
        for mode in MODES:
            name = f"msrv-{mode}.txt"
            require(test_ids((out / name).read_text(), TEST_COUNT) ==
                    test_ids((PROFILE / name).read_text()) | TAC_CASES,
                    f"Rust test drift {mode}")
        self.run("build", "cargo", "build", "--locked", "--offline", "--bin", "aiplus")
        self.run("expressions", PY, E / "p1-mir-expression-statements/replay.py", "target/debug/aiplus")
        self.run("production", "bash", E / "mir-expression-correspondence/rust.sh", out)
        self.run("affected", "bash", E / "mir-gate-impact/replay.sh", out / "affected")
        for name in ("mcb", "ftc", "fts", "mcb_mio", "mcb_ecfr"):
            filename = name + "-review.json"
            require(read(out / "affected" / filename) == expected_review(filename),
                    "affected evidence " + name)
        for key, test in (("MLR", "mlr2972597"), ("LRC", "lrc29725104")):
            filename = key.lower() + "-witness.tsv"
            self.run(test, "cargo", "test", "--locked", "--offline", "--test", test,
                     env=dict(os.environ, **{key + "_WITNESS_PATH": str(out / filename)}))
            require(sha(out / filename) == sha(HISTORY / filename), "witness mismatch " + key)
        self.run("references", PY, E / "mir-reference-paths/check.py", out / "paths.json")
        require(read(out / "paths.json") == read(E / "mir-reference-paths/paths.json"), "mapping drift")

    def execute(self, archive, scratch):
        out = self.out
        sources = check_inputs()
        write(out / "sources.json", sources)
        for tool, args, version in (("rustc", ["-V"], "rustc 1.75.0 "),
                                    ("cargo", ["-V"], "cargo 1.75.0 "),
                                    ("lean", ["-v"], "6caaee842e94")):
            self.run(tool, tool, *args)
            require(version in (out / (tool + ".log")).read_text(), "version " + tool)
        with ThreadPoolExecutor(max_workers=3) as pool:
            old = pool.submit(self.history, scratch / "parent", archive)
            lean = pool.submit(self.run, "formal", PY, ROOT / "scripts/gate_lean.py", out)
            release = pool.submit(self.run, "release", "bash", "verify.sh", "--out",
                                  out / "gate", expected=1)
            self.candidate()
            old.result()
            lean.result()
            producer = release.result()
        gate_lean.compare(out)
        code = self.run("atomic", PY, "conformance/atomic_gate.py", "--evidence", out / "gate",
                        "--out", out / "REQUIREMENT_STATUS.json", expected=2)
        status = read(out / "REQUIREMENT_STATUS.json")
        check_status(status)
        self.run("ctr", PY, "conformance/ctr_fix1.py", out, str(producer), str(code))
        self.run("parser", PY, E / "p1-nfr019-parser-replay/replay.py", "target/debug/aiplus",
                 out / "gate")
        require(sources == check_inputs() == read(out / "gate/report.json")["source_sha256"],
                "source inventory changed during run")
        return dict(technical="PASS", binding=status["binding"], historical_checks=58,
                    rust_tests_per_mode=TEST_COUNT, modes=MODES, public=148, extended=169,
                    production_cases=4202, discarded=4202, historical=4458, functional=298)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    archive = args.archive.resolve(strict=True)
    out = args.output.resolve()
    require(not out.is_relative_to(ROOT), "use a new output directory outside the checkout")
    require(__debug__ and sys.platform == "linux", "Linux and assertions required")
    os.environ.update(RUSTUP_TOOLCHAIN="1.75.0", CARGO_NET_OFFLINE="true", CARGO_BUILD_JOBS="4",
                      ELAN_TOOLCHAIN="leanprover/lean4:v4.19.0", PYTHONDONTWRITEBYTECODE="1")
    for key in ("CARGO_TARGET_DIR", "PYTHONOPTIMIZE", "PYTHONPATH"):
        os.environ.pop(key, None)
    require(shutil.disk_usage(gettempdir()).free >= 25 * 1024**3, "insufficient space")
    out.mkdir()
    gate = Gate(out)
    summary = dict(technical="FAIL", production="BLOCKED", independent_acceptance="PENDING",
                   historical_commit=verify.PARENT, commit=git("rev-parse", "HEAD"),
                   steps=gate.steps, universal_rust_proof="OPEN")
    try:
        with TemporaryDirectory(prefix="full-gate-v2-") as tmp:
            os.environ["TMPDIR"] = tmp
            summary.update(gate.execute(archive, Path(tmp)))
    except Exception as exc:
        summary["error"] = str(exc)
        raise
    finally:
        write(out / "summary.json", summary)
        write(out / "manifest.json", inventory(out))
        print("technical", summary["technical"], "production BLOCKED", flush=True)


if __name__ == "__main__":
    main()
