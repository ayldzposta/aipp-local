"""Observe the descriptor before and after a deferred close during RUN005."""

import os
import runpy
from pathlib import Path
from tempfile import TemporaryDirectory


FOLDER = Path(__file__).resolve().parent
run = runpy.run_path(str(FOLDER.parent / "p1-fr015-collector-scope/replay.py"))["run"]
build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
run(["rustc", "--version"])
run(["git", "rev-parse", "HEAD"])
run(["cargo", "build", "--locked", "--offline", "--lib"])
with TemporaryDirectory(prefix="p1-fr035-output-file-") as directory:
    probe = Path(directory) / "probe"
    fixture = Path(directory) / "data.txt"
    fixture.write_text("fixture\n", encoding="ascii")
    run(["rustc", "--edition=2021", FOLDER / "probe.rs", "--extern", f"aiplus={build / 'libaiplus.rlib'}",
         "-L", f"dependency={build / 'deps'}", "-o", probe])
    run([probe, fixture])
run(["cargo", "test", "--locked", "--offline", "--test", "fsa283", "--test", "ecf284", "--test", "mir_cleanup"])
