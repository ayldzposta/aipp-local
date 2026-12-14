"""Check dotted module imports and exact project-linking diagnostics."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("dotted-import", "import pkg.util\nfn main(){print(util.answer())}",
     {"pkg/util.aipp": "fn answer()->Int{return 42}"}, b"42\n", b""),
    ("missing-module", "import missing\nfn main(){}", {},
     b"", b"0..0: MOD001: module not found\n"),
    ("import-cycle", "import util\nfn main(){}", {"util.aipp": "import main\nfn f(){}"},
     b"", b"0..0: MOD003: circular import\n"),
    ("alias-collision", "import a.util\nimport b.util\nfn main(){}",
     {"a/util.aipp": "fn f(){}", "b/util.aipp": "fn f(){}"},
     b"", b"0..0: MOD004: import alias collision\n"),
    ("missing-export", "import util\nfn main(){util.missing()}", {"util.aipp": "fn f(){}"},
     b"", b"0..0: MOD006: unknown module export\n"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    for index, (name, source, modules, output, diagnostic) in enumerate(CASES):
        with TemporaryDirectory(prefix="p1-mod001-") as directory:
            root = Path(directory)
            entry = root / "main.aipp"
            for relative, text in {"main.aipp": source, **modules}.items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text + "\n", encoding="ascii")
            expected = (int(bool(diagnostic)), output, diagnostic)
            for offset, mode in enumerate(("run-project", "run-project-mir"), 1):
                result = subprocess.run([binary, mode, entry], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout, result.stderr)
                print(f"echo{2*index+offset} {name} {mode} exit={actual[0]} "
                      f"stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
