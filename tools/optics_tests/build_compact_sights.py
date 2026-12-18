"""Repack the VR archive with smaller native marks on short optics 01 to 04 and long 02.

Run with Python 3.11+, WolvenKit CLI, 0.3.1.5's original cyberpunkvrport.archive
and the game's basegame_4_gamedata.archive. WORK must be a new directory. The
result is WORK/out/cyberpunkvrport.archive. Neither input is modified.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess

SOURCE = "53db18a021531749e8ebf0c6a3c7adf4111708010418df4d013601e977280fe8"
SCOPES = Path("base/gameplay/gui/widgets/crosshair/scopes")
SCALE = {
    "x_2_assymetric_round_p1": 0.44,
    "scope_short_01_01_back": 0.50,
    "scope_short_02_01_back": 0.43,
    "scope_short_02_01_front": 0.43,
    "generic_scope_01_rear": 0.42,
    "scope_short_04_01_back": 0.38,
}


def widgets(node):
    if isinstance(node, list):
        for child in node:
            yield from widgets(child)
    elif isinstance(node, dict):
        if "layout" in node and "name" in node and node.get("$type", "").startswith("ink"):
            yield node
        for child in node.values():
            yield from widgets(child)


def compact(key, doc):
    count = 0
    for widget in widgets(doc["Data"]["RootChunk"]["libraryItems"]):
        name = widget["name"]["$value"]
        if key == "x_2_assymetric_round_p1":
            # Only the red aiming dot. The white range marks and carrier ring stay fixed.
            if name != "dot1" or widget.get("texturePart", {}).get("$value") != "dot":
                continue
        elif key.startswith("scope_short_02"):
            # Resize whole centered cursor groups. The four corners must remain joined.
            if (name, widget["$type"]) not in {
                ("reticle_0", "inkVerticalPanelWidget"),
                ("reticle_0_hover", "inkVerticalPanelWidget"),
                ("reticle_1", "inkCanvasWidget"),
                ("inkRectangleWidget15", "inkRectangleWidget"),
            }:
                continue
        elif name not in ("dot", "dot1", "dot2", "dot3", "black_dot"):
            continue
        pivot = widget["renderTransformPivot"]
        if pivot["X"] != 0.5 or pivot["Y"] != 0.5:
            raise ValueError(f"{key} changed pivot for {name}")
        scale = widget["renderTransform"]["scale"]
        for axis in ("X", "Y"):
            scale[axis] = round(scale[axis] * SCALE[key], 5)
        if widget.get("texturePart", {}).get("$value") == "soft_dot":
            widget["opacity"] = round(widget["opacity"] * 0.35, 5)
        count += 1
    if count < 2:
        raise ValueError(f"{key} had only {count} center elements")
    return count


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def manifest(folder):
    return {p.relative_to(folder): digest(p) for p in folder.rglob("*") if p.is_file()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("cli", "vr_archive", "game_archive", "work"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    if digest(args.vr_archive) != SOURCE:
        raise ValueError("Expected the unmodified upstream VR archive from 0.3.1.5")
    work = args.work
    work.mkdir(parents=True, exist_ok=False)
    stage, out, raw, cooked = [work / x for x in ("cyberpunkvrport", "out", "raw", "cooked")]
    for path in (stage, out, raw, cooked):
        path.mkdir()

    def wk(*argv):
        with (work / "wolvenkit.log").open("ab") as log:
            subprocess.run([args.cli, *argv], stdout=log, stderr=log, check=True)

    wk("unbundle", args.vr_archive, "-o", stage)
    before = manifest(stage)
    if len(before) != 2023:
        raise ValueError("Incomplete VR archive or missing hash list")
    wk("unbundle", args.game_archive, "-o", raw, "-r", r"(scope_short_02_01_(front|back)|x_2_assymetric_round_p1)\.inkwidget$")
    for key in SCALE:
        rel = SCOPES / (key + ".inkwidget")
        if rel in before:
            shutil.copyfile(stage / rel, raw / rel)
    wk("convert", "serialize", raw, "-o", cooked)
    for key in SCALE:
        rel = SCOPES / (key + ".inkwidget")
        file, = cooked.rglob(rel.name + ".json")
        doc = json.loads(file.read_bytes())
        print(key, compact(key, doc))
        doc["Header"]["ArchiveFileName"] = str(rel).replace("/", "\\")
        file.write_text(json.dumps(doc, separators=(",", ":")), encoding="utf-8")
    wk("convert", "deserialize", cooked, "-o", cooked)
    for key in SCALE:
        rel = SCOPES / (key + ".inkwidget")
        file, = cooked.rglob(rel.name)
        shutil.copyfile(file, stage / rel)
    wk("pack", stage, "-o", out)
    result = out / "cyberpunkvrport.archive"
    wk("unbundle", result, "-o", work / "verify")
    after = manifest(work / "verify")
    changes = {SCOPES / (k + ".inkwidget") for k in SCALE}
    if after != manifest(stage) or before.keys() - after.keys() or \
            {k for k in after if after[k] != before.get(k)} != changes:
        raise ValueError("Unexpected archive difference. Do not deploy this repack.")
    print(len(after), "entries verified", digest(result))


if __name__ == "__main__":
    main()
