"""Compare core EBNF list cases through four production CLI entry points."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


CASES = (
    ("member-trailing-commas", "struct P{x:Int,}\nenum E{A,}\nfn main(){let p=P{x:3,};print(p.x)}", None),
    ("member-newlines", "struct P{\nx:Int\n}\nenum E{\nA\n}\nfn main(){let p=P{\nx:3\n};print(p.x)}", None),
    ("call-trailing-comma", "fn main(){print(3,)}", "18..19: expected expression"),
    ("parameter-trailing-comma", "fn f(x:Int,){}\nfn main(){}", "11..12: expected identifier"),
    ("generic-trailing-comma", "fn f[T,](x:T){}\nfn main(){}", "7..8: expected identifier"),
    ("list-trailing-comma", "fn main(){let x=[3,]}", "19..20: expected expression"),
    ("type-trailing-comma", "fn main(){let x:List[Int,]=[3]}", "25..26: expected identifier"),
    ("enum-payload-trailing-comma", "enum E{B(Int,)}\nfn main(){print(3)}", "13..14: expected identifier"),
    ("enum-empty-payload", "enum E{A()}\nfn main(){print(3)}", "9..10: expected payload type"),
    ("enum-empty", "enum E{}\nfn main(){print(3)}", "8..9: expected enum variant"),
    ("enum-single-variant", "enum E{A}\nfn main(){print(3)}", None),
    ("struct-empty", "struct E{}\nfn main(){let e=E();print(3)}", None),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    modes = {"syntax": b"syntax OK\n", "check": b"semantic OK\n", "run": b"3\n", "run-mir": b"3\n"}
    with TemporaryDirectory(prefix="p1-syn002-lists-") as directory:
        for name, source, failure in CASES:
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            for mode, output in modes.items():
                command = [binary, mode, path]
                result = subprocess.run(command, capture_output=True, timeout=15)
                stderr = result.stderr.replace(bytes(path), b"<source>")
                if failure:
                    span, message = failure.split(": ", 1)
                    expected = 1, b"", f"<source>:{span}: PAR001: {message}\n".encode("ascii")
                else:
                    expected = 0, output, b""
                actual = result.returncode, result.stdout, stderr
                print(f"+ {shlex.join(map(str, command))} [{name}]")
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                assert actual == expected, (name, mode, expected, actual)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
