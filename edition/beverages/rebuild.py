"""Rebuild the source art, vessel meshes and fill layers in a new work directory."""

import argparse
import base64
import numpy as np
from PIL import Image
import json
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ED = HERE.parent
CELLAR = ED / "models/vr_cellar_r123/betapatch/vr_cellar"


def load(file):
    return json.loads(file.read_bytes())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--blender", type=Path, required=True)
    parser.add_argument("--wk", type=Path, required=True)
    args = parser.parse_args()
    root = args.out.resolve()
    root.mkdir(parents=True, exist_ok=False)
    for name in (
        "art",
        "original",
        "input",
        "raw",
        "liquid",
        "fill",
        "stage",
        "baked-models",
        "read-models",
        "bc",
        "bc-check",
    ):
        (root / name).mkdir()

    def run(*cmd):
        subprocess.run(list(map(str, cmd)), cwd=ED.parent, check=True)

    def python(name, *extra):
        run(sys.executable, "-B", HERE / (name + ".py"), *extra)

    wk = args.wk.resolve(strict=True)
    python("artwork", root / "labels")
    run(
        args.blender.resolve(strict=True),
        "-b",
        "--factory-startup",
        "--python-exit-code",
        "1",
        "-P",
        HERE / "vessels.py",
        "--",
        root,
    )
    python("fluid", root)
    ids = load(HERE / "items.json")
    catalog = load(ED / "catalog.json")
    fluids = load(ED / "fluids.json")
    for fname in ("wrap_100.mi", "tinted_105.mi"):
        shutil.copyfile(CELLAR / fname, root / "input" / fname)
    for key in ids:
        entry = catalog[int(key) - 59]
        assert entry["id"] == int(key)
        for name in entry["meshes"]:
            shutil.copyfile(CELLAR / name, root / "input" / name)
    for archive in (ED / "core/archive/pc/mod").glob("vr_pour*.archive"):
        target = root / archive.stem
        target.mkdir()
        run(wk, "unbundle", archive, "-o", target)
        for key in ids:
            for f in set(fluids[key]["stages"]):
                part = target / "betapatch/vr_cellar" / f
                if part.exists():
                    shutil.copyfile(part, root / "liquid" / f)
    for src, dst in [("input", "raw"), ("liquid", "fill")]:
        run(wk, "convert", "serialize", root / src, "-o", root / dst)
    python("assemble", root)
    run(wk, "convert", "deserialize", root / "stage", "-o", root / "baked-models")
    run(wk, "convert", "serialize", root / "baked-models", "-o", root / "read-models")
    python("audit", root)
    # Reuse our own 2K mip-chain settings. The importer replaces all image data.
    for png in (root / "labels").glob("*.png"):
        name = png.stem + ".xbm"
        shutil.copyfile(CELLAR / name, root / "bc" / name)
    # CLI 9.1.1 can exit 3 on --keep when there are no non-texture buffers.
    # Require the successful count AND a decoded match for every print.
    report = subprocess.run(
        [wk, "import", root / "labels", "-k", "-o", root / "bc"],
        cwd=ED.parent,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    print(report.stdout.decode(errors="replace"))
    if report.returncode and not (
        report.returncode == 3
        and b"Imported 32/32 file(s)" in report.stdout
        and b"No buffers found to rebuild" in report.stdout
    ):
        report.check_returncode()
    run(wk, "convert", "serialize", root / "bc", "-o", root / "bc-check")
    for f in (root / "bc-check").glob("*.xbm.json"):
        x = load(f)["Data"]["RootChunk"]
        assert x["width"] == x["height"] == 2048
        assert x["setup"]["isGamma"] and x["setup"]["compression"] == "TCM_DXTNoAlpha"
        blob = x["renderTextureResource"]["renderResourceBlobPC"]["Data"]
        if blob["header"]["textureInfo"]["mipCount"] != 12:
            raise ValueError(f"Wrong mip count in {f.name}")
        data = base64.b64decode(blob["textureData"]["Bytes"], validate=True)
        tex = Image.frombytes("RGBA", (2048, 2048), data, "bcn", 1)
        art = Image.open(root / "labels" / f.name.replace(".xbm.json", ".png")).convert("RGB")
        delta = np.abs(np.asarray(tex)[::-11, ::11, :3].astype(int) - np.asarray(art)[::11, ::11].astype(int))
        if delta.mean() > 8 or len(data) != 2796216:
            raise ValueError(f"Texture verification failed for {f.name}")
    assert len(list((root / "bc-check").glob("*.xbm.json"))) == 32
    print("Rebuilt and checked", len(ids), "beverages in", root)


if __name__ == "__main__":
    main()
