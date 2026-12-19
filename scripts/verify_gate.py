"""Recompute the candidate decision and packet integrity without writing the packet."""
from pathlib import Path
import re
import sys
import full_gate as gate
from full_gate import read, require, sha, ROOT, E, HISTORY, PROFILE, MODES
import atomic_gate
import ctr_fix1


def check_packet(out, digest):
    require(__debug__, "assertions required")
    manifest = out / "manifest.json"
    require(sha(manifest) == digest, "manifest pin")
    require(gate.inventory(out) == read(manifest), "packet membership or content")
    summary = read(out / "summary.json")
    require(summary["technical"] == "PASS" and summary["production"] == "BLOCKED"
            and summary["independent_acceptance"] == "PENDING"
            and summary["universal_rust_proof"] == "OPEN", "invalid technical decision")
    require(summary["historical_commit"] == gate.verify.PARENT, "wrong parent")
    counts = dict(historical_checks=58, rust_tests_per_mode=gate.TEST_COUNT, modes=list(MODES),
                  public=148, extended=169, production_cases=4202, discarded=4202,
                  historical=4458, functional=298)
    require(all(summary[k] == v for k, v in counts.items()), "coverage drift")
    run = summary["commit"]
    require(re.fullmatch("[a-f0-9]{40}", run), "invalid commit")
    gate.git("merge-base", "--is-ancestor", run, "HEAD")
    require(not gate.git("diff", "--name-only", run, "HEAD", "--", "scripts/full_gate.py",
                         "scripts/gate_lean.py"), "gate implementation changed")
    expected = set("rustc cargo lean historical-packet historical-prp cargo-check matrix build "
                   "expressions production affected mlr2972597 lrc29725104 references formal "
                   "release atomic ctr parser".split())
    require(summary["steps"].keys() == expected, "step inventory")
    for step, record in summary["steps"].items():
        require(record["exit"] == {"atomic": 2, "release": 1}.get(step, 0), "exit " + step)
    history = read(out / "parent.json")
    require(history.keys() == read(E / "mir-gate-impact/results/parent.json").keys()
            and len(history) == 58 and all(c["exit"] == 0 for c in history.values()), "parent checks")
    packet = read(out / "historical-packet.log")
    require(packet["manifest_entries"] == 303 and packet["source_hashes"] == 852
            and packet["full_gate_exit_code"] == 0 and packet["atomic_gate_exit_code"] == 2,
            "historical packet")
    require(gate.source_hashes(ROOT) == read(out / "sources.json") ==
            gate.candidate_sources(), "source inventory")
    for mode in MODES:
        name = f"msrv-{mode}.txt"
        result = (out / name).read_text()
        require(result.endswith("exit=0\n") and gate.test_ids(result, gate.TEST_COUNT) ==
                gate.test_ids((PROFILE / name).read_text()) | gate.TAC_CASES, mode)
    status = atomic_gate.evaluate(out / "gate")
    gate.check_status(status)
    require(status == read(out / "REQUIREMENT_STATUS.json") and
            summary["binding"] == status["binding"], "candidate decision drift")
    ctr_fix1.run(out, summary["steps"]["release"]["exit"], status["exit_code"])
    gate.gate_lean.compare(out)
    for name in ("mcb", "ftc", "fts", "mcb_mio", "mcb_ecfr"):
        review = name + "-review.json"
        require(read(out / "affected" / review) == gate.expected_review(review),
                "affected review " + name)
    for name in ("mcb", "mcb-mio", "mcb-ecfr", "ewr", "mit", "mlr", "lrc"):
        rel = name + "-witness.tsv"
        folder = out if name in ("mlr", "lrc") else out / "affected"
        require(sha(folder / rel) == sha(HISTORY / rel), "changed witness " + name)
    require(read(out / "paths.json") == read(E / "mir-reference-paths/paths.json"), "mapping drift")
    print("verified", run, "binding", status["binding"], "production BLOCKED")


if __name__ == "__main__":
    check_packet(Path(sys.argv[1]).resolve(), sys.argv[2])
