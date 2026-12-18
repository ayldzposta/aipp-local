"""Check reserved intrinsic declarations and local value bindings."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


APIS = {"print": '"hello"', "length": "[1]", "byte_length": '"abc"', "abs": "3"}
MODES = ("run", "run-mir", "run-project", "run-project-mir")


def cases(name, argument):
    declaration = f"fn {name}(){{}}"
    prefix = f"fn main(){{println(1);let {name}=7;"
    call = f"{name}({argument})"
    return (
        ("declaration", declaration + "\nfn main(){}", (
            f"0..{len(declaration)}: SEM002: duplicate or reserved declaration",
            "0..0: MOD006: reserved function name",
        )),
        ("local-value", f"fn main(){{let {name}=7;println({name})}}", None),
        ("local-call", prefix + call + "}", (
            f"{len(prefix)}..{len(prefix) + len(call)}: SEM007: binding is not callable",
        ) * 2),
    )


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-qg10-name-binding-") as directory:
        path = Path(directory) / "main.aipp"
        for name, argument in APIS.items():
            for label, source, diagnostics in cases(name, argument):
                path.write_text(source + "\n", encoding="ascii")
                for mode in MODES:
                    command = [binary, mode, path]
                    result = subprocess.run(command, capture_output=True, timeout=15)
                    stderr = result.stderr.replace(bytes(path), b"<source>")
                    expected = (0, b"7\n", b"")
                    if diagnostics:
                        standalone, project = diagnostics
                        linked = mode.startswith("run-project")
                        message = project if linked else standalone
                        prefix = "" if linked else "<source>:"
                        expected = (1, b"", f"{prefix}{message}\n".encode("ascii"))
                    actual = result.returncode, result.stdout, stderr
                    print(f"+ {shlex.join(map(str, command))} [{name}:{label}]")
                    print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                    assert actual == expected, (name, label, mode, expected, actual)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
