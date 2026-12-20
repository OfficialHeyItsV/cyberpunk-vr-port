"""Build the optional art-only MO2 companion locally from Blade Protocol VR 1.5.1."""
import argparse
from pathlib import Path
import zipfile

# Our own renderer supplies the wrist mesh, camera and player arms. Mount only
# the shared resources and the katana's ArchiveXL component declarations.
FILES = tuple("archive/pc/mod/PhysicalCombatOverhaulVRMantis" + suffix for suffix in (
    "Assets.archive", "Hybrid.archive", "Katana.archive", "Katana.archive.xl"
))


def build(source, destination):
    with zipfile.ZipFile(source) as package:
        names = package.namelist()
        for name in FILES:
            if names.count(name) != 1 or package.getinfo(name).file_size > 64 * 1024 * 1024:
                raise ValueError(f"Expected the original 1.5.1 package containing {name}")
        data = {name: package.read(name) for name in FILES}
    if not all(data[k].startswith(b"RDAR") for k in FILES if k.endswith(".archive")):
        raise ValueError("Invalid REDengine archive")
    with zipfile.ZipFile(destination, "x", zipfile.ZIP_DEFLATED) as out:
        for path, blob in data.items():
            out.writestr(path, blob)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    build(args.source, args.destination)
