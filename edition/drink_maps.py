"""Pack private copies of the 39 drink maps needed by the consumables."""
import json
from pathlib import Path
import shutil


ROOT = Path(__file__).resolve().parent
DRINK_MAPS = "archive/pc/mod/vr_drink_maps.archive"


def classic_archive(source, mods):
    if source is not None:
        return source.resolve(strict=True)
    if mods is not None:
        candidates = list(mods.glob("*/archive/pc/mod/*HD Drinks.archive"))
        if len(candidates) == 1:
            return candidates[0]
    raise SystemExit("Supply --classic-drinks with the path to the extracted HD Drinks .archive from Classic Drinks 1.3.")


def tableware_archive(source, mods):
    if source is not None:
        return source.resolve(strict=True)
    if mods is not None:
        candidates = list(mods.glob("*/archive/pc/mod/*ImprovedBottlesAndTableware.archive"))
        if len(candidates) == 1:
            return candidates[0]
    raise SystemExit("Supply --tableware with the extracted Improved Bottles and Tableware 0.2 .archive.")


def pack_drink_maps(tool, archive, tableware, tmp, core, wk, require):
    expected = json.loads((ROOT / "drink-maps.json").read_bytes())
    for name, source in (("classic", archive), ("tableware", tableware)):
        folder = tmp / name
        folder.mkdir()
        wk(tool, "unbundle", source, "-o", folder)
    model = tmp / "vr_drink_maps"
    private = model / "betapatch/vr_drinks"
    private.mkdir(parents=True)
    for name, row in expected.items():
        src = tmp / row["pack"]
        path = src / row["path"]
        if not path.is_file():
            # WolvenKit may extract a resource under its numeric depot hash.
            h = 14695981039346656037
            for c in row["path"].encode():
                h = (h ^ c) * 1099511628211 & 0xffffffffffffffff
            path = src / (str(h) + ".xbm")
        require(path, row["sha256"])
        shutil.copyfile(path, private / name)
    dst = core / DRINK_MAPS
    dst.parent.mkdir(parents=True, exist_ok=True)
    wk(tool, "pack", model, "-o", dst.parent)
    if not dst.is_file():
        raise SystemExit("WolvenKit did not produce the drink texture archive")
    verify_drink_maps(tool, dst, tmp / "check_drinks", wk, require)


def verify_drink_maps(tool, archive, folder, wk, require):
    """Check the actual packed files and the materials that will request them."""
    expected = json.loads((ROOT / "drink-maps.json").read_bytes())
    folder.mkdir()
    wk(tool, "unbundle", archive, "-o", folder)
    private = folder / "betapatch/vr_drinks"
    if {p.name for p in private.glob("*.xbm")} != set(expected):
        raise SystemExit("The packed drink textures differ from drink-maps.json")
    src = ROOT / "models/vr_cellar_r123/betapatch/vr_cellar"
    materials = b"\0".join(p.read_bytes() for p in src.glob("*.mi"))
    for name, entry in expected.items():
        require(private / name, entry["sha256"])
        if ("betapatch\\vr_drinks\\" + name).encode() not in materials:
            raise SystemExit(f"No drink material requests the packed map {name}")
        if entry["path"].encode() in materials:
            raise SystemExit(f"Unresolved original texture path in drink materials for {name}")
