"""Review static call sites using the pinned compiler's textual MIR output."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
os.environ.update(RUSTUP_TOOLCHAIN="1.75.0", CARGO_NET_OFFLINE="true")
os.environ.pop("CARGO_TARGET_DIR", None)
ROUTES = {
    "fuel_instruction_boundary": ["observed"],
    "fuel_terminator_boundary": ["observed"],
    "countdown_progress": ["observed"],
    "initial_and_scalar": ["check", "observed"],
    "alias_copy": ["run"],
    "nested_unwind": ["nested", "fixture"],
    "double_panic": ["fixture"],
    "interrupted_return_transfer": ["source", "execute"],
    "export_ewr_witness": ["fixture"],
    "export_identity_witness": ["run"],
    "export_mcb_witnesses": ["observed"],
}
# Candidate source spans and specific operations reviewed at c5e0cbd.
SITES = {
    "fn execute": (210, "fn execute<W:Write,const PROFILE:bool>"),
    "fn run_exceptional_trace": (343, "pub fn run_exceptional_trace<W:Write>"),
    "lifecycle_events": (205, "s.lifecycle_events.push(RuntimeLifecycleEvent"),
    "frame_handles": (220, "frame_handles:stack.iter().map"),
    "fuel.checked_sub(1)": (231, "*fuel=fuel.checked_sub(1)"),
}


def run(*args):
    print("+", shlex.join(map(str, args)), flush=True)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=300)
    print(p.stdout.rstrip(), "exit=" + str(p.returncode), sep="\n", flush=True)
    p.check_returncode()
    return p.stdout


def functions(path, out, *args):
    run("rustc", "--edition=2021", "--emit=mir", *args, "-o", out, path)
    bodies = {}
    for match in re.finditer(r"^fn ([^(\n]+)\(.*?^\}", out.read_text(), re.M | re.S):
        bodies.setdefault(match[1], []).append(match[0])
    return bodies


def body(functions, name):
    matches = functions[name]
    assert len(matches) == 1, name
    return matches[0]


def call(functions, caller, callee):
    pattern = r" = " + re.escape(callee) + r"(?:::[^\n(]+)?\(.*?\) -> "
    assert re.search(pattern, body(functions, caller)), (caller, callee)


def site(lines, anchor, number):
    operation = SITES[anchor][1]
    return operation in lines[number - 1]


def validate_operation(lib, anchor, owner):
    if anchor == "lifecycle_events":
        call(lib, "mir::execute", owner)
        call(lib, owner, "Vec::<RuntimeLifecycleEvent>::push")
    elif anchor == "frame_handles":
        assert re.search(r" = TraceStep \{ .*frame_handles: move ", body(lib, owner))
        call(lib, "run_exceptional_trace", owner + "::<W, false>")
    elif anchor == "fuel.checked_sub(1)":
        assert re.search(r"::checked_sub\(move _\d+, const 1_usize\)", body(lib, owner))
        assert "closure@src/mir.rs:222:" in body(lib, owner)
        assert owner.startswith("mir::execute::")
    else:
        raise ValueError(anchor)


def main(tmp, output):
    assert run("rustc", "-V").startswith("rustc 1.75.0 ")
    run("git", "rev-parse", "HEAD")
    run("cargo", "build", "--offline", "--locked", "--lib")
    lib = functions("src/lib.rs", tmp / "lib.mir", "--crate-name", "aiplus", "--crate-type", "lib")
    call(lib, "run_exceptional_trace", "mir::execute::<W, false>")
    call(lib, "mir::execute", "lifecycle_event")
    call(lib, "lifecycle_event", "Vec::<RuntimeLifecycleEvent>::push")
    assert re.search(r" = TraceStep \{ .*frame_handles: move ", body(lib, "mir::execute"))
    fuel = [name for name in lib if re.fullmatch(r"mir::execute::\{closure#\d+\}", name)
            and "::checked_sub(" in body(lib, name)]
    assert len(fuel) == 1 and "closure@src/mir.rs:222:" in body(lib, fuel[0])
    assert re.search(r"::checked_sub\(move _\d+, const 1_usize\)", body(lib, fuel[0]))
    print("general fuel closure", fuel[0])
    alternatives = {
        "lifecycle_events": ("lifecycle_event", "trace_terminal"),
        "frame_handles": ("mir::execute", "trace_terminal"),
        "fuel.checked_sub(1)": (fuel[0], "scalar_execute"),
    }
    for anchor, (owner, wrong) in alternatives.items():
        validate_operation(lib, anchor, owner)
        assert body(lib, wrong)
        try:
            validate_operation(lib, anchor, wrong)
        except AssertionError:
            print("rejected alternate function", anchor, wrong)
        else:
            raise AssertionError("alternate function accepted")
    source = Path("src/mir.rs").read_bytes()
    lines = source.decode().splitlines()
    current = json.loads(Path("evidence/mir-expression-candidate/gate/report.json").read_text())["source_sha256"]
    assert hashlib.sha256(source).hexdigest() == current["src/mir.rs"]
    mappings = json.loads(Path("conformance/FCR_2972585.json").read_text())["mappings"]
    mappings += json.loads(Path("conformance/FCR2_29725103.json").read_text())
    emitted, tested, rows = {}, set(), []
    for row in mappings:
        proof, rust, test = row["references"]
        if rust["path"] != "src/mir.rs":
            continue
        assert row["status"] == "PARTIAL_MAPPING"
        for ref in (proof, test):
            data = Path(ref["path"]).read_bytes()
            assert hashlib.sha256(data).hexdigest() == ref["sha256"] == current[ref["path"]]
            assert ref["anchor"] in data.decode()
        lean = Path(proof["path"]).read_text().splitlines()
        namespace, theorem = row["theorem"].rsplit(".", 1)
        assert "namespace " + namespace in lean
        [decl] = [i for i, line in enumerate(lean, 1) if line.startswith("theorem " + theorem + " ")]
        suite = Path(test["path"]).stem
        if suite not in emitted:
            emitted[suite] = functions(test["path"], tmp / (suite + ".mir"), "--test",
                                       "--extern", "aiplus=target/debug/libaiplus.rlib",
                                       "-L", "dependency=target/debug/deps")
        symbols = emitted[suite]
        name = test["anchor"].removeprefix("fn ").removesuffix("(")
        if name == "audit":
            call(symbols, "run", "audit")
            name = "export_identity_witness"
        route = [name, *ROUTES[name], "run_exceptional_trace"]
        for caller, callee in zip(route, route[1:]):
            call(symbols, caller, callee)
        if (suite, name) not in tested:
            result = run("cargo", "test", "--locked", "--offline", "--test", suite, name, "--", "--exact")
            assert f"test {name} ... ok" in result and "1 passed; 0 failed; 0 ignored" in result
            tested.add((suite, name))
        anchor = rust["anchor"]
        number, operation = SITES[anchor]
        assert anchor in lines[number - 1] and site(lines, anchor, number)
        assert sum(operation in line for line in lines) == 1, operation
        other = [i for i, line in enumerate(lines, 1) if i != number and anchor in line]
        assert all(not site(lines, anchor, i) for i in other)
        owner = alternatives[anchor][0] if anchor in alternatives else (
            "mir::execute" if anchor == "fn execute" else "run_exceptional_trace")
        rows.append(dict(owner=owner, theorem=row["theorem"], lean=proof["path"], declaration_line=decl,
                         test=test["path"], route=route, original_test_anchor=test["anchor"],
                         operation=operation, candidate_line=number, excluded_lines=other,
                         status=row["status"]))
    assert len(rows) == 24 and len(tested) == 11 and len(emitted) == 9
    assert sum(bool(row["excluded_lines"]) for row in rows) == 16
    print("distinct excluded candidate lines", len({n for row in rows for n in row["excluded_lines"]}))
    output.write_text(json.dumps(rows, indent=2) + "\n")
    print("mappings", len(rows), "tests", len(tested), "suites", len(emitted))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with TemporaryDirectory() as folder:
        main(Path(folder), Path(sys.argv[1]))
