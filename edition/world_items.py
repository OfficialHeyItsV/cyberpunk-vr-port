"""Build record-specific consumable entities from a local 2.50 installation.

All authored paths are private to this mod. The factory does not redirect any
stock depot path or alter quest scenes. The game supplies the item object's
interaction, scanning and inventory components at package time.
"""
from copy import deepcopy
from pathlib import Path
import csv
import json
import zlib


ROOT = Path(__file__).resolve().parent
DEPOT = r"betapatch\vr_consume"
WORLD = "archive/pc/mod/vr_world_items.archive"
FACTORY = DEPOT + r"\items.csv"
APP = DEPOT + r"\items.app"
SOURCES = {
    "consumables.csv": "C9AA551812D0B7B5905C819A89AC6F9AED830B2ABD84FF4283870743CD29ACC7",
    "base_food_item.ent": "83ADC060203A70454EAAA53A6E2FC2D6122B1267E37B74749623CEACB2483FEB",
    "base_food_item.app": "FFD2CBDAA76C19C7338497682F14542D7A213A96850597193296CCBF84FAEEBA",
}


def records():
    catalog = json.loads((ROOT / "catalog.json").read_bytes())
    valid = {(r, m["meshes"][0]) for m in catalog for r in m["records"]}
    with (ROOT / "world-records.tsv").open(encoding="utf8", newline="") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    if len(rows) != 169 or {m["record"] for m in rows} != {r for r, _ in valid}:
        raise ValueError("Wrong set of consumable records")
    for row in rows:
        key = row["record"]
        code = (len(key) << 32) | zlib.crc32(key.encode("ascii"))
        if int(row["hash"], 16) != code or (key, row["model"].split("\\")[-1]) not in valid:
            raise ValueError("Catalog mismatch for " + key)
        row["name"] = f"vrcons_{code:010x}"
    # Preserve reviewed vanilla world appearances without changing wheel interactions.
    stock = {80, 90, 93, 94, 95, 96, 101, 175, 176, 179, 180, 181, 182, 186, 199, 200, 201, 202, 203, 206}
    keep = {record for entry in catalog if entry["id"] in stock for record in entry["records"]}
    selected = [r for r in rows if r["record"] not in keep]
    if len(keep) != len(stock) or len(selected) != 149:
        raise ValueError("Unexpected world appearance selection")
    return selected


def components(row):
    yield row["mesh"], row["look"], row["mask"]
    if row["liquid"]:
        yield row["liquid"], "default", row["liquid_mask"]


def write_json(path, doc):
    doc["Header"]["ArchiveFileName"] = ""
    path.write_bytes(json.dumps(doc, separators=(",", ":")).encode())


def build_definitions(src, dst, rows):
    def load(name):
        return json.loads((src / (name + ".json")).read_bytes())

    ent, app, factory = map(load, ("base_food_item.ent", "base_food_item.app", "consumables.csv"))
    template = ent["Data"]["RootChunk"]
    entry = template["appearances"][0]
    entry["appearanceResource"]["DepotPath"]["$value"] = APP
    table = factory["Data"]["RootChunk"]
    table["data"] = table["compiledData"] = []
    resource = app["Data"]["RootChunk"]
    sample = next(a for a in resource["appearances"] if a["Data"]["name"]["$value"] == "generic_food")
    resource["appearances"] = []
    resource["DismWoundConfig"]["Configs"] = []
    handle = 0
    for index, row in enumerate(rows):
        name = row["name"]
        table["data"].append([name, DEPOT + "\\" + name + ".ent", "FALSE"])
        entry["name"]["$value"] = name
        entry["appearanceName"]["$value"] = name
        default = deepcopy(entry)
        default["name"]["$value"] = "default"
        template["appearances"] = [entry, default]
        write_json(dst / (name + ".ent.json"), ent)

        appearance = deepcopy(sample)
        appearance["HandleId"] = str(handle)
        handle += 1
        definition = appearance["Data"]
        definition["name"]["$value"] = name
        compiled = definition["compiledData"]
        compiled["BufferId"] = str(index)
        package = compiled["Data"]
        prototype = package["Chunks"][0]
        dep = definition["resolvedDependencies"][0]
        package["Chunks"], package["CruidDict"] = [], {}
        definition["components"], definition["resolvedDependencies"] = [], []
        for part, (path, look, mask) in enumerate(components(row)):
            if not path.startswith("betapatch\\vr_cellar\\") or not path.endswith(".mesh"):
                raise ValueError("Unexpected item resource " + path)
            mesh = deepcopy(prototype)
            mesh["mesh"]["DepotPath"]["$value"] = path
            mesh["meshAppearance"]["$value"] = look
            mesh["chunkMask"] = mask
            mesh["name"]["$value"] = "vr_liquid" if part else "vr_item"
            mesh["id"] = str(0x2A7B000000000000 + index * 2 + part)
            mesh["parentTransform"]["HandleId"] = str(handle)
            package["Chunks"].append(mesh)
            package["CruidDict"][str(part)] = mesh["id"]
            editable = deepcopy(mesh)
            editable["parentTransform"] = {"HandleRefId": str(handle)}
            definition["components"].append(editable)
            handle += 1
            dependency = deepcopy(dep)
            dependency["DepotPath"]["$value"] = path
            definition["resolvedDependencies"].append(dependency)
        resource["appearances"].append(appearance)
    write_json(dst / "items.csv.json", factory)
    write_json(dst / "items.app.json", app)


def check_definitions(src, rows):
    def read(name):
        return json.loads((src / (name + ".json")).read_bytes())["Data"]["RootChunk"]

    table = read("items.csv")
    entities = [[r["name"], DEPOT + "\\" + r["name"] + ".ent", "FALSE"] for r in rows]
    if table["compiledData"] != entities or table["data"] != entities:
        raise ValueError("Factory rows did not survive conversion")
    appearances = {a["Data"]["name"]["$value"]: a["Data"] for a in read("items.app")["appearances"]}
    if len(appearances) != len(rows):
        raise ValueError("Wrong number of appearances")
    for row in rows:
        name = row["name"]
        ent = read(name + ".ent")
        links = {a["name"]["$value"]: (a["appearanceResource"]["DepotPath"]["$value"],
                 a["appearanceName"]["$value"]) for a in ent["appearances"]}
        if links != {name: (APP, name), "default": (APP, name)} or ent["entity"]["Data"]["$type"] != "gameItemObject":
            raise ValueError("Invalid item template for " + name)
        definition = appearances[name]
        for group in [definition["components"], definition["compiledData"]["Data"]["Chunks"]]:
            actual = [(c["mesh"]["DepotPath"]["$value"], c["meshAppearance"]["$value"], c["chunkMask"]) for c in group]
            if actual != list(components(row)):
                raise ValueError(f"Wrong meshes or visibility mask for {name}: {actual}")


def make_world(tool, game, tmp, core, wk, require):
    dirs = [tmp / d for d in ("stock", "source", "author", "vr_world_items", "recheck")]
    stock, source, author, staging, check = dirs
    depot = staging / DEPOT
    for folder in [*dirs, depot]:
        folder.mkdir(parents=True, exist_ok=True)
    wk(tool, "unbundle", game / "archive/pc/content/basegame_4_gamedata.archive", "-o", stock,
       "-r", r"(^|[\\/])((food[\\/]base_food_item\.ent)|(food[\\/]appearances[\\/]base_food_item\.app)|(factories[\\/]items[\\/]consumables\.csv))$")
    files = {p.name: p for p in stock.rglob("*") if p.is_file()}
    for name, sha in SOURCES.items():
        require(files[name], sha)
    wk(tool, "convert", "serialize", *files.values(), "-o", source)
    rows = records()
    build_definitions(source, author, rows)
    wk(tool, "convert", "deserialize", author, "-o", depot)
    if len(list(depot.glob("*.ent"))) != len(rows):
        raise ValueError("Missing world item templates")
    wk(tool, "convert", "serialize", depot, "-o", check)
    check_definitions(check, rows)
    target = core / WORLD
    target.parent.mkdir(parents=True, exist_ok=True)
    wk(tool, "pack", staging, "-o", target.parent)
    if not target.is_file():
        raise ValueError("Missing world archive")
    target.with_suffix(".archive.xl").write_bytes(f"factories:\n  - {FACTORY}\n".encode())
    tweaks = core / "r6/tweaks/vr_world_items.yaml"
    tweaks.parent.mkdir(parents=True, exist_ok=True)
    content = ["# Individual world appearances. Preserve the original actions, stats and icons.\n"]
    for r in rows:
        content.append(f"{r['record']}:\n  entityName: {r['name']}\n  appearanceName: {r['name']}\n")
    tweaks.write_bytes("\n".join(content).encode())
