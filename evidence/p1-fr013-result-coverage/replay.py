"""Trial Result coverage with two propagation frames and exact CLI outcomes."""

import hashlib
import runpy
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


OK = "fn f()->Result[Int,Bool]{return Ok(7)}\n"
ERR = "fn f()->Result[Int,Bool]{return Err(false)}\n"
CHAIN = (
    "fn g()->Result[Int,Bool]{print(1);let x=f()?;print(x);return Ok(x+1)}\n"
    "fn h()->Result[Int,Bool]{print(2);let x=g()?;print(x);return Ok(x+1)}\n"
    "fn main(){h();print(3)}"
)


def main(binary, gate_dir):
    common = runpy.run_path(str(ROOT / "evidence/p1-fr003-fr004-binding-coverage/replay.py"))
    refs = common["refs"]
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    registered = unique(load(CONFORMANCE / "differential.json"))
    names = ("result_try_ok", "result_try_err")
    cases = {name: (registered[name]["source"], registered[name]["stdout"].encode(), b"") for name in names}
    cases.update({
        "nested-ok": (OK + CHAIN, b"2\n1\n7\n8\n3\n", b""),
        "nested-err": (ERR + CHAIN, b"2\n1\n3\n", b""),
        "non-result-context": (OK + "fn main(){let x=f()?;print(x)}", b"",
                               b"<source>:55..59: SEM006: incompatible Result propagation\n"),
        "incompatible-error": (ERR + "fn g()->Result[Int,String]{let x=f()?;return Ok(x)}\nfn main(){g();print(3)}",
                               b"", b"<source>:77..81: SEM006: incompatible Result propagation\n"),
    })
    common["replay"](binary, cases)

    policies = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))
    for ident, bound, negative, boundary in (
        ("FR-013-A", "result_try_ok", "non-result-context", "nested-ok"),
        ("FR-013-B", "result_try_err", "incompatible-error", "nested-err"),
    ):
        policy = policies[ident]
        observed = dict(gate["criteria_details"][ident]["test_results"])
        assert observed == dict.fromkeys(refs("differential", bound), "PASS")
        assert not coverage_complete(policy, list(observed), observed)
        groups = dict(policy["groups"], negative=refs("trial", negative), boundary=refs("trial", boundary))
        observed.update(dict.fromkeys(groups["negative"] + groups["boundary"], "PASS"))
        assert coverage_complete(dict(policy, groups=groups), list(observed), observed)
        for ref in observed:
            remaining = {key: value for key, value in observed.items() if key != ref}
            assert not coverage_complete(dict(policy, groups=groups), list(observed), remaining), ref
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
