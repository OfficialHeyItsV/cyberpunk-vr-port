"""Validate the bundled drink models and their material and texture dependencies."""
import hashlib
import json
import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MODELS = ROOT / "models/vr_cellar_r123/betapatch/vr_cellar"
DRINKS = (
    63, 67, 68, 69, 72, 73, 74, 103, 104, 105, 106, 107, 112, 113, 114,
    117, 119, 120, 121, 122, 123, 124, 158, 161, 162, 164, 165, 166, 167,
    168, 169, 170, 171, 207, 208, 214, 215, 216,
)
REFERENCE = re.compile(rb"betapatch\\vr_cellar\\([a-z0-9_]+\.(?:mesh|mi|xbm))")


def read(name):
    return json.loads((ROOT / name).read_bytes())


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest().upper()


def main():
    resources = read("resources.json")
    assert set(resources) == {p.name for p in MODELS.iterdir()}
    dependencies = {}
    for name, expected in resources.items():
        path = MODELS / name
        assert digest(path) == expected, name
        if path.suffix in (".mesh", ".mi"):
            data = path.read_bytes().lower()
            assert b"betapatch\\vr_drinks\\" not in data and b"table_glass_" not in data, name
            refs = {m.decode("ascii") for m in REFERENCE.findall(data)}
            assert refs <= resources.keys(), (name, refs - resources.keys())
            dependencies[name] = refs

    catalog = {r["id"]: r for r in read("catalog.json")}
    fluids = read("fluids.json")
    models = {m for i in DRINKS for m in catalog[i]["meshes"]}
    stages = {m for i in DRINKS for m in fluids[str(i)]["stages"]}
    assert len(models) == 83 and len(stages) == 108
    materials = {k for k in resources if k.startswith("vr147_") and k.endswith(".mi")}
    textures = {k for k in resources if k.startswith("vr147_") and k.endswith(".xbm")}
    assert len(materials) == 51 and len(textures) == 37
    assert all(dependencies[m] & materials for m in models)
    assert materials <= set().union(*(dependencies[m] for m in models))
    assert textures <= set().union(*(dependencies[m] for m in materials))
    for i in DRINKS:
        plate = f"vr147_plate{i}.mi"
        if plate in materials:
            assert f"vr147_plate{i}_d.xbm" in dependencies[plate]
            assert plate in dependencies[catalog[i]["meshes"][0]], i
    cans = [r for r in catalog.values() if r["action"] == "Pop tab and sip"]
    assert len(cans) == 24
    for can in cans:
        mesh, = can["meshes"]
        assert "vr147_metal.mi" in dependencies[mesh], mesh
    for i in (105, 106):
        assert not any(f"hiportrait{i}" in name for name in resources)
        for mesh in catalog[i]["meshes"]:
            assert f"vr147_hiwrap{i}.mi" in dependencies[mesh]
    runtime = read("runtime.json")
    pours = {k for k in runtime if k.startswith("core/archive/pc/mod/vr_pour_")}
    assert len(pours) == 3
    for name in pours | {"resources.json"}:
        assert digest(ROOT / name) == runtime[name], name
    print(f"Checked {len(resources)} resources and {len(DRINKS)} drink designs.")


if __name__ == "__main__":
    main()
