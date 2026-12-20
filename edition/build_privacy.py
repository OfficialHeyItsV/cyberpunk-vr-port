"""Keep local paths out of the distributable DLLs and reject unsafe packages."""
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def cargo(command):
    env = os.environ.copy()
    flags = env.get("CARGO_ENCODED_RUSTFLAGS")
    args = flags.split("\x1f") if flags else env.get("RUSTFLAGS", "").split()
    home = Path.home()
    roots = {home: "/home-build", Path(env.get("CARGO_HOME", home / ".cargo")): "/cargo",
             ROOT: "/src", Path.cwd(): "/crate"}
    if "--target-dir" in command:
        roots[Path(command[command.index("--target-dir") + 1]).resolve()] = "/target"
    # rustc uses the last applicable mapping. Include verbatim Windows paths.
    for root, label in sorted(roots.items(), key=lambda pair: len(str(pair[0]))):
        for spelling in sorted({str(root), root.as_posix(), "\\\\?\\" + str(root)}):
            args.append(f"--remap-path-prefix={spelling}={label}")
    if "scc-lib" in command:
        args.append("-Clink-arg=/PDBALTPATH:scc_lib.pdb")
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(args)
    return subprocess.call(command, env=env)


def check_bytes(data, name):
    raw = data.lower()
    # Never put a matched path, account name, or machine name in a build log.
    paths = [str(Path.home()), str(ROOT), "\\users\\", "/home/", "\\documents and settings\\"]
    for enc in ("utf-8", "utf-16le"):
        for path in paths:
            for form in (path, path.replace("\\", "/")):
                if form.lower().encode(enc) in raw:
                    raise SystemExit(f"Private path detected in {name}")
        for key in ("USERNAME", "COMPUTERNAME"):
            value = os.getenv(key, "").lower()
            if len(value) >= 4 and value not in {"user", "admin", "root", "runner", "administrator", "system", "build"}:
                if value.encode(enc) in raw:
                    raise SystemExit(f"Local identifier detected in {name}")
    for match in re.finditer(rb"RSDS.{20}([^\x00]{1,1024}\.pdb)\x00", data, re.S | re.I):
        if any(c in match[1] for c in (b"/", b"\\")):
            raise SystemExit(f"Nonportable symbol path in {name}")


def check(path):
    # Bound the memory cost on large REDengine archives. Detect a path
    # split at the read boundary, including a UTF-16 CodeView record.
    with path.open("rb") as f:
        overlap = b""
        while block := f.read(4 * 1024 * 1024):
            data = overlap + block
            check_bytes(data, path.name)
            overlap = data[-4096:]


if __name__ == "__main__":
    if sys.argv[1] == "cargo":
        sys.exit(cargo(sys.argv[2:]))
    if sys.argv[1] != "check" or len(sys.argv) < 3:
        raise SystemExit("Expected cargo command or check FILE...")
    for file in sys.argv[2:]:
        check(Path(file))
