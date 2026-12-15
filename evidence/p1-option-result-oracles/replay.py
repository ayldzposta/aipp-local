"""Replay Optional fallback and Result propagation through both CLI modes."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

FALLBACK = "fn fallback()->Int{print(9);return 4}\n"
RESULT_OK = "fn f()->Result[Int,Bool]{return Ok(7)}\n"
RESULT_ERR = "fn f()->Result[Int,Bool]{return Err(false)}\n"
PROPAGATE = "fn g()->Result[Int,Bool]{let x=f()?;print(x);return Ok(x)}\nfn main(){g();print(3)}"
CASES = (
    ("some", FALLBACK + "fn main(){let x:Int?=Some(8);print(x??fallback())}", "8\n", ""),
    ("none", FALLBACK + "fn main(){let x:Int?=none;print(x??fallback())}", "9\n4\n", ""),
    ("ok-continues", RESULT_OK + PROPAGATE, "7\n3\n", ""),
    ("err-returns", RESULT_ERR + PROPAGATE, "3\n", ""),
    ("incompatible-error", RESULT_ERR
     + "fn g()->Result[Int,String]{let x=f()?;return Ok(x)}\nfn main(){g();print(3)}", "", "77..81"),
    ("non-result-context", RESULT_OK + "fn main(){let x=f()?;print(x)}", "", "55..59"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-option-result-") as folder:
        for name, source, output, span in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                diagnostic = f"<source>:{span}: SEM006: incompatible Result propagation\n"
                expected = (1, b"", diagnostic.encode()) if span else (0, output.encode(), b"")
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
