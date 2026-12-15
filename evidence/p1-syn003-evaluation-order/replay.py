"""Check distinct SYN-003 order, associativity and rejection oracles."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

OPERANDS = (
    "fn left()->Int{print(1);return 10}\n"
    "fn right()->Int{print(2);return 3}\n"
)
CASES = (
    ("operand-order", OPERANDS + "fn main(){print(left()-right())}", "1\n2\n7\n", ""),
    ("argument-order", OPERANDS + "fn sub(a:Int,b:Int)->Int{return a-b}\n"
     "fn main(){print(sub(left(),right()))}", "1\n2\n7\n", ""),
    ("left-associative", "fn main(){print(10-3-2)}", "5\n", ""),
    ("short-circuit", "fn mark()->Bool{print(9);return true}\n"
     "fn main(){print(false&&mark());print(true||mark())}", "false\ntrue\n", ""),
    ("comparison-chain", "fn main(){print(1<2<3)}", "", "19..20"),
    ("range-chain", "fn main(){let r=1..2..3}", "", "20..22"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-syn003-evaluation-order-") as folder:
        for name, source, output, span in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                diagnostic = f"<source>:{span}: PAR001: chained non-associative operator\n"
                expected = (1, b"", diagnostic.encode()) if span else (0, output.encode(), b"")
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
