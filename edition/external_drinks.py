"""Public build variant. Only material references change in the VR item archive."""
from collections import Counter
import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parent
PRIVATE = "betapatch\\vr_drinks\\"
SUBDIR = Path("betapatch/vr_cellar")


def replace_paths(node, paths, used):
    if isinstance(node, list):
        for child in node:
            replace_paths(child, paths, used)
    elif isinstance(node, dict):
        path = node.get("DepotPath")
        if isinstance(path, dict) and str(path.get("$value", "")).startswith(PRIVATE):
            key = path["$value"]
            if key not in paths:
                raise SystemExit(f"Unmapped drink material reference {key}")
            used.add(key)
            path["$value"] = paths[key]
        for child in node.values():
            replace_paths(child, paths, used)


def external_materials(tool, model, tmp, wk):
    data = json.loads((ROOT / "drink-maps.json").read_bytes())
    paths = {PRIVATE + k: v["path"] for k, v in data.items()}
    if len(set(paths.values())) != 39 or not all(p.startswith("base\\") for p in paths.values()):
        raise SystemExit("Unexpected external drink map set")
    public = tmp / model.name
    shutil.copytree(model, public)
    raw, docs, fixed, ready, check = (tmp / ("external_" + n)
                                       for n in ("raw", "docs", "fixed", "ready", "check"))
    for folder in (raw, docs, fixed, ready, check):
        folder.mkdir()
    for f in (model / SUBDIR).glob("*.mi"):
        if PRIVATE.encode() in f.read_bytes():
            shutil.copyfile(f, raw / f.name)
    wk(tool, "convert", "serialize", raw, "-o", docs)
    used = set()
    for f in docs.glob("*.mi.json"):
        obj = json.loads(f.read_bytes())
        replace_paths(obj["Data"], paths, used)
        (fixed / f.name).write_bytes(json.dumps(obj, separators=(",", ":")).encode())
    names = {f.name for f in raw.glob("*.mi")}
    if used != set(paths) or len(names) != 32:
        raise SystemExit("Expected 32 material instances referencing all 39 drink maps")
    wk(tool, "convert", "deserialize", fixed, "-o", ready)
    wk(tool, "convert", "serialize", ready, "-o", check)
    for name in names:
        doc = name + ".json"
        if json.loads((fixed / doc).read_bytes())["Data"] != json.loads((check / doc).read_bytes())["Data"]:
            raise SystemExit(f"Material round trip failed at {name}")
        shutil.copyfile(ready / name, public / SUBDIR / name)
    return public


def verify_external(tool, model, archive, tmp, wk, sha):
    folder = tmp / "external_unpacked"
    folder.mkdir()
    wk(tool, "unbundle", archive, "-o", folder)
    # WolvenKit can return numeric filenames for custom depot paths.
    expected = Counter(sha(p) for p in model.rglob("*") if p.is_file())
    actual = Counter(sha(p) for p in folder.rglob("*") if p.is_file())
    if expected != actual or sum(actual.values()) != 978:
        raise SystemExit("Public item pack differs from the verified staging tree")
    for path in folder.rglob("*.mi"):
        if PRIVATE.encode() in path.read_bytes():
            raise SystemExit(f"Private material path left in {path.name}")
    if (archive.parent / "vr_drink_maps.archive").exists():
        raise SystemExit("Private texture archive present in public build")
    print("Verified 978 item resources, 32 converted materials and 39 external maps", flush=True)
