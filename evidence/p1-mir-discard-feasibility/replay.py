"""Check verified in-memory MIR variants across five configurations."""

import os
import runpy
from pathlib import Path
from tempfile import TemporaryDirectory


FOLDER = Path(__file__).resolve().parent
COLLECTOR = runpy.run_path(str(FOLDER.parent / "p1-fr015-collector-scope/replay.py"))
run = COLLECTOR["run"]
build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
run(["rustc", "--version"])
run(["git", "rev-parse", "HEAD"])
with TemporaryDirectory(prefix="p1-discard-feasibility-") as folder:
    binary = Path(folder) / "probe"
    for mode in ("default", "arena", "reserve", "all_dead", "combined"):
        features = COLLECTOR["MODES"][mode]
        print(f"config={mode}", flush=True)
        options = ["--features", features] if features else []
        run(["cargo", "build", "--locked", "--offline", *options, "--lib"])
        run(["rustc", "--edition=2021", FOLDER / "probe.rs", "--extern", f"aiplus={build / 'libaiplus.rlib'}",
             "-L", f"dependency={build / 'deps'}", "-o", binary])
        run([binary])
run(["cargo", "test", "--locked", "--offline", "--test", "uro2972572", "--test", "mir_cleanup", "--test", "mir", "--test", "mir_unwind"])
