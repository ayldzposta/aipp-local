"""Check file state and cleanup in both command-line execution modes."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = {
    "live-read": ('let s=file_read(h)?;print(s);file_close(h);return Ok(true)', b"fixture\ndone\n"),
    "repeat-close": ('let a=h;print(file_closed(h));file_close(a);file_close(h);'
                     'print(file_closed(h));return Ok(true)', b"false\ntrue\ndone\n"),
    "closed-read": ('file_close(h);let s=file_read(h)?;print(s);return Ok(true)', b"done\n"),
    "defer-return": ('defer{print(file_closed(h))};defer{file_close(h)};return Ok(true)',
                     b"true\ndone\n"),
    "defer-error": ('defer{print(file_closed(h))};defer{file_close(h)};return Err("failure")',
                    b"true\ndone\n"),
}


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-mem003-") as folder:
        root = Path(folder)
        (root / "payload.txt").write_text("fixture", encoding="ascii")
        for name, (body, output) in CASES.items():
            source = root / f"{name}.aipp"
            source.write_text(
                'fn f()->Result[Bool,String]{let h=file_open("payload.txt")?;'
                + body + '}\nfn main(){f();print("done")}\n', encoding="ascii"
            )
            for mode in ("run", "run-mir"):
                result = subprocess.run(
                    [binary, "--allow-read", root, mode, source], capture_output=True, timeout=15
                )
                actual = (result.returncode, result.stdout, result.stderr)
                expected = (0, output, b"")
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
