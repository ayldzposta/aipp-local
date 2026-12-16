"""Check the QG-10 standard-library spellings on actual project entry points."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


MODES = ("check-project", "run-project", "run-project-mir")
OK = (0, b"project semantic OK\n", b"")


def reject(message):
    return 1, b"", (message + "\n").encode("utf-8")


def success(text):
    return 0, text.encode("utf-8"), b""


def accepts(text):
    return OK, success(text), success(text)


def rejects(message):
    return (reject(message),) * len(MODES)


CASES = (
    ("plain-abs", "fn main(){print(abs(0-3))}", accepts("3\n")),
    ("imported-abs", "import std.math\nfn main(){print(abs(0-3))}", accepts("3\n")),
    ("short-math", "import std.math\nfn main(){print(math.abs(0-3))}",
     rejects("32..45: SEM009: method calls not implemented")),
    ("full-math", "import std.math\nfn main(){print(std.math.abs(0-3))}",
     rejects("32..49: SEM009: call target not implemented")),
    ("imported-unary", "import std.math\nfn main(){print(abs(-3))}",
     (OK, success("3\n"), reject("0..0: MIR001: unsupported MIR construct"))),
    ("bare-length-and-bytes", "import std.collections\nimport std.string\n"
     'fn main(){let xs:List[Int]=[];print(length(xs));print(byte_length("é"))}', accepts("0\n2\n")),
    ("qualified-length", "import std.collections\nfn main(){print(collections.length([true]))}",
     rejects("39..65: SEM009: method calls not implemented")),
    ("qualified-bytes", 'import std.string\nfn main(){print(string.byte_length("é"))}',
     rejects("34..58: SEM009: method calls not implemented")),
    ("ordinary-module-control", "import helper\nfn main(){print(helper.answer())}", accepts("3\n")),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-project-library-") as folder:
        root = Path(folder)
        (root / "helper.aipp").write_text("fn answer()->Int{return 3}\n", encoding="ascii")
        for name, source, outcomes in CASES:
            entry = root / f"{name}.aipp"
            entry.write_text(source + "\n", encoding="utf-8")
            for mode, expected in zip(MODES, outcomes):
                command = [binary, mode, entry]
                print("+", shlex.join(map(str, command)), flush=True)
                result = subprocess.run(command, capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout, result.stderr)
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}", flush=True)
                assert actual == expected, (name, mode, expected, actual)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
