"""Mutate only temporary exports. Require specific rejection reasons."""

import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import sys

from verify import CANDIDATE, GATE, MODEL, PINS, export, require, run, verify_packet


def reject(folder, pin, reason):
    try:
        verify_packet(folder, pin)
    except ValueError as exc:
        require(str(exc) == reason, f"wrong rejection: {exc}")
        print("rejected", reason)
    else:
        raise RuntimeError(f"accepted mutation: {reason}")


with TemporaryDirectory(prefix="mir-negative-review-") as tmp:
    root = Path(tmp) / "candidate"
    export(CANDIDATE, root)
    model = root / MODEL
    gate = root / GATE
    verify_packet(model, PINS[MODEL])
    verify_packet(gate, PINS[GATE])
    witness = model / "discard.tsv"
    original = witness.read_bytes()
    witness.write_bytes(original.replace(b"0\t0\t0\n", b"0\t0\t1\n", 1))
    reject(model, PINS[MODEL], "packet digest discard.tsv")
    manifest = model / "SHA256SUMS"
    manifest.write_text(manifest.read_text().replace(
        hashlib.sha256(original).hexdigest(), hashlib.sha256(witness.read_bytes()).hexdigest()))
    reject(model, PINS[MODEL], "manifest identity")
    extra = gate / "unexpected.txt"
    extra.write_text("unregistered evidence")
    reject(gate, PINS[GATE], "packet membership")
    # Put the extra file outside the packet before testing a missing member.
    extra.rename(Path(tmp) / "extra.txt")
    (gate / "msrv-arena.txt").rename(Path(tmp) / "missing.txt")
    reject(gate, PINS[GATE], "packet membership")

    # Start with another clean snapshot for the real atomic gate.
    other = Path(tmp) / "sources"
    export(CANDIDATE, other)
    report = Path(tmp) / "result.json"

    def evaluate(code):
        run(other, sys.executable, "conformance/atomic_gate.py", "--evidence", GATE + "/gate",
            "--out", report, expected=code)
        return json.loads(report.read_text())

    require(evaluate(2)["evidence_integrity_checked"], "clean export failed")
    source = other / "src/mir.rs"
    saved = source.read_bytes()
    source.write_bytes(saved + b"\n")
    require(evaluate(3)["error"] == "source hash mismatch", "modified source")
    source.write_bytes(saved)
    (other / "tests/mir_expression_statements.rs").rename(Path(tmp) / "removed.rs")
    require(evaluate(3)["error"] == "source manifest incomplete or unexpected", "removed test")
    print("packet_rejections=4 source_rejections=2")
