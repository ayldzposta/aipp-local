"""Check canonical module identity across three local import graphs."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

COMMON = {"shared.aipp": "fn value()->Int{return 20}"}
DIAMOND = {
    **COMMON,
    "left.aipp": "import shared\nfn value()->Int{return shared.value()+1}",
    "right.aipp": "import shared\nfn value()->Int{return shared.value()+2}",
    "main.aipp": "import left\nimport right\nfn main(){print(left.value());print(right.value())}",
}
DIAMOND_ORDER = ("shared.aipp", "left.aipp", "right.aipp", "main.aipp")
CASES = (
    ("diamond", DIAMOND, None, DIAMOND_ORDER, b"21\n22\n"),
    ("duplicate-import", {**DIAMOND, "main.aipp": "import left\n" + DIAMOND["main.aipp"]},
     None, DIAMOND_ORDER, b"21\n22\n"),
    ("canonical-alias", {
        **COMMON,
        "main.aipp": "import shared\nimport second\nfn main(){print(shared.value());print(second.value())}",
    }, "second.aipp", ("shared.aipp", "main.aipp"), b"20\n20\n"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    for name, sources, alias, order, runtime_output in CASES:
        with TemporaryDirectory(prefix="p1-module-identity-") as directory:
            root = Path(directory).resolve()
            for filename, source in sources.items():
                (root / filename).write_text(source + "\n", encoding="ascii")
            if alias:
                (root / alias).symlink_to("shared.aipp")
            listing = "".join(f"<root>/{filename}\n" for filename in order).encode()
            expected = {
                "modules": listing,
                "check-project": b"project semantic OK\n",
                "run-project": runtime_output,
                "run-project-mir": runtime_output,
            }
            for mode, output in expected.items():
                result = subprocess.run(
                    [binary, mode, root / "main.aipp"], capture_output=True, timeout=15
                )
                actual = (result.returncode, result.stdout.replace(str(root).encode(), b"<root>"),
                          result.stderr)
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != (0, output, b""):
                    raise SystemExit(f"{name} {mode}: unexpected output")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
