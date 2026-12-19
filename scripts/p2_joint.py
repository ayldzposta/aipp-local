"""Run historical TAC consumers against the shared allocation audit in a disposable build."""
from pathlib import Path
import shutil
import sys
import tempfile

from p2_pressure import install_joint, run
from p2_return import CASES, cases
import p2_result


def replay(tree, folder):
    shutil.copytree("src", tree / "src")
    for name in ("Cargo.toml", "Cargo.lock"):
        shutil.copyfile(name, tree / name)
    install_joint(tree)
    cost = run("cargo", "test", "--locked", "--offline", "--lib",
               "p2_cost::coordinated", "--", "--exact", "--nocapture", cwd=tree)
    if "test result: ok. 1 passed; 0 failed;" not in cost or "COST payload=" not in cost:
        raise ValueError("missing coordinated cost regression")
    (folder / "cost.log").write_text(cost)
    (tree / "tests").mkdir()
    (tree / "src/bin").mkdir(exist_ok=True)
    specs = [
        ("tests/tac_prior_transfer.rs", "    (steps, bytes)", "m, &steps, &bytes", 4),
        ("tests/tac_graph.rs", "    let remaining = tac_check_history", "&m, &t, &out", 24),
        ("scripts/p2_overwrite.rs", "    tac_check_history(&m, &t, &out, LIMIT).unwrap();",
         "&m, &t, &out", 24),
        ("scripts/p2_return.rs", "    semantic_correspondence::tac_check_history(&program, &trace, &out, 2_000_000).unwrap();",
         "&program, &trace, &out", len(CASES) + len(p2_result.CASES)),
    ]
    for source, marker, args, count in specs:
        path = Path(source)
        code = path.read_text()
        if code.count(marker) != 1:
            raise ValueError(f"ambiguous observation site in {source}")
        code = code.replace(marker, f"    aiplus::p2_joint::verify({args});\n" + marker)
        test = source.startswith("tests/")
        target = tree / ("tests" if test else "src/bin") / path.name
        target.write_text(code)
        cmd = ["cargo", "test" if test else "run", "--locked", "--offline",
               "--test" if test else "--bin", path.stem, "--"]
        if test:
            cmd += ["--nocapture", "--test-threads=1"]
        elif path.stem == "p2_return":
            cmd += cases()
            for name, (mode, actions, value) in p2_result.CASES.items():
                cmd += [name, p2_result.source(mode, actions, value), mode, str(value)]
        log = run(*cmd, cwd=tree)
        (folder / (path.stem + ".log")).write_text(log)
        if sum(line.startswith(("JOINT ", "SCALAR ")) for line in log.splitlines()) != count:
            raise ValueError(f"incomplete joint replay for {source}")


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    with tempfile.TemporaryDirectory() as directory:
        replay(Path(directory), out)
