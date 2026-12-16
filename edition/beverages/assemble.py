"""Assemble custom vessel geometry while preserving the VR prop's attachment contract."""

import sys, json, copy
import numpy as np
from pathlib import Path
from surface import root, unpack, finish, new_mesh, unit

D = Path(sys.argv[1])
read = lambda p: json.loads(p.read_bytes())
ed = Path.cwd() / "edition"
cat = read(ed / "catalog.json")
profiles = read(D / "profiles.json")
generated = read(D / "parts.json")
fl = read(ed / "fluids.json")
path = "betapatch\\vr_cellar\\"
raw = lambda file: read(D / "raw" / (file + ".json"))


def write(n, d):
    d["Header"]["ArchiveFileName"] = path + n
    (D / "stage" / (n + ".json")).write_text(json.dumps(d, separators=(",", ":")), encoding="utf8")


def channel(d, k, v):
    for f in d["Data"]["RootChunk"]["values"]:
        if k in f:
            if isinstance(v, str):
                f[k]["DepotPath"]["$value"] = v
            else:
                f[k] = v
            return
    raise KeyError(k)


glasses = {
    63: "092e17",
    67: "ab7324",
    68: "3a3328",
    103: "084db8",
    104: "0556d8",
    105: "713217",
    106: "885916",
    107: "602e10",
    207: "5e2288",
    216: "281a16",
    208: "e6f4fb",
    214: "e3f1fb",
    215: "f4f6fb",
}
cans = [int(i) for i in generated if "alloy" in generated[i]]


def shade(i):
    return f"brew_{i:03}"


def materials():
    for key, names in generated.items():
        i = int(key)
        if "label" in names:
            a = raw("wrap_100.mi")
            channel(a, "BaseColor", path + shade(i) + "_d.xbm")
            if i in cans and i not in (72, 74, 169):
                channel(a, "Roughness", path + "satin_r.xbm")
            write(shade(i) + ".mi", a)
        if i in glasses:
            if i in (103, 104):
                # Opaque, enamel blue exterior. Existing crown caps are separate.
                a = raw("wrap_100.mi")
                channel(a, "BaseColor", path + "surfaces_d.xbm")
            else:
                a = raw("tinted_105.mi")
                r, g, b = bytes.fromhex(glasses[i])
                channel(a, "TintColor", {"$type": "Color", "Alpha": 255, "Red": r, "Green": g, "Blue": b})
                channel(a, "FrontFacesReflectionPower", 0.62 if i < 208 or i == 216 else 0.82)
                channel(a, "BackFacesReflectionPower", 0.0)
                channel(a, "SurfaceMetalness", 0.0)
                channel(a, "NormalStrength", 0.0)
                channel(a, "IOR", 1.49)
            write(shade(i) + "_wall.mi", a)


def package(i, name, stage, geo, liq, inside):
    src = D / ("fill" if inside else "raw") / (name + ".json")
    doc = read(src)
    o, b, h, B = root(doc)
    templates = h["renderChunkInfos"]
    tags = [x["$value"] for x in o["appearances"][0]["Data"]["chunkMaterials"]]
    materials = {
        q["name"]["$value"]: o["externalMaterials"][q["index"]]["DepotPath"]["$value"]
        for q in o["materialEntries"]
    }
    scale, off = [np.array([h[k][a] for a in "XYZ"]) for k in ("quantizationScale", "quantizationOffset")]
    entries = []

    def fresh(key, ref=None):
        mat = "label" if key == "label" else key
        shader = (
            ref
            or {
                "label": shade(i),
                "glass": shade(i) + "_wall",
                "inner": shade(i) + "_wall",
                "coil": "metal",
                "trim": "metal",
                "gold": "metal",
                "alloy": "metal",
                "seal": "metal",
                "tab": "metal",
            }[key]
        )
        p = geo[key + "_v"]
        tri = geo[key + "_t"]
        uv = geo[key + "_uv"]
        if i in [103, 104] and key == "glass":
            uv = np.tile([10.5 / 32, 31.5 / 32], (len(p), 1))
        # Weld vertex normals across the longitudinal UV seam only.
        a, b1, c = p[tri].transpose(1, 0, 2)
        face = unit(np.cross(b1 - a, c - a))
        _, inv = np.unique(p.round(4), axis=0, return_inverse=True)
        inv = inv.ravel()
        N = np.zeros((inv.max() + 1, 3))
        for ix in tri.T:
            np.add.at(N, inv[ix], face)
        # Keep the deck normal flat at the rolled edges of the brushed lid.
        if key == "alloy":
            at = np.isclose(p[:, 2], p[:, 2].max() - 3.5, atol=0.01)
            N[inv[at]] = [0.0, 0.0, 1.0]
        entries.append((mat, path + shader + ".mi", p, tri[:, ::-1], uv, unit(N)[inv], None, templates[0]))

    def old(j):
        streams, t = unpack(templates[j], B, h)
        p = (np.frombuffer(streams[0], "<i2").reshape(-1, 4)[:, :3] / 32767 * scale + off) * 1000
        entries.append((tags[j], materials[tags[j]], p, t, None, None, streams, templates[j]))

    if i in cans and not inside:
        for k in ("label", "alloy", "seal", "tab"):
            fresh(k)
    else:
        first = fl[str(i)]["first"][stage] if inside else -1
        for j, key in enumerate(tags):
            if key.startswith("fluid") and liq is not None:
                seq = j - first if inside else 0
                assert 0 <= seq < 50
                idx = str(stage) + "_" + str(seq)
                p = liq[idx + "p"]
                t = liq[idx + "t"]
                normal = liq[idx + "n"]
                s, _ = unpack(templates[j], B, h)
                uv = np.tile(np.frombuffer(s[1], "<f2", 2), (len(p), 1))
                entries.append((key, materials[key], p, t[:, ::-1], uv, normal, None, templates[j]))
            elif i in (103, 104) and not inside:
                if key.startswith("top_"):
                    old(j)
                elif key in ("shell", "glass"):
                    fresh("glass")
                    fresh("label")
                    fresh("gold")
                    fresh("trim")
            elif i in (208, 214, 215) and key in ("inner", "glass"):
                fresh(key)
            elif key in ("metal", "coil") and i == 63:
                fresh("coil")
            elif key == "label":
                if i not in (63, 67, 207):
                    fresh("label")
            elif key == "cafe" or (key == "transfer" and i in [68, 69, 107]):
                fresh("label")
            elif i != 69 and key in ("crystal", "shell"):
                fresh("glass")
            else:
                old(j)
        if i in (63, 67, 207):
            fresh("label")
        if inside:
            assert [j for j, e in enumerate(entries) if e[0].startswith("fluid")] == list(range(first, first + 50))
    assert len(entries) <= 64
    lo = np.min([e[2].min(0) for e in entries], 0) * 0.001
    hi = np.max([e[2].max(0) for e in entries], 0) * 0.001
    sc = (hi - lo) * 0.50015 + 1e-7
    origin = (hi + lo) * 0.5
    for j, a in enumerate("XYZ"):
        h["quantizationScale"][a] = float(sc[j])
        h["quantizationOffset"][a] = float(origin[j])
        o["boundingBox"]["Min"][a] = float(origin[j] - sc[j])
        o["boundingBox"]["Max"][a] = float(origin[j] + sc[j])
    chunks = []
    slots = []
    uses = {}
    for key, link, p, t, uv, n, streams, template in entries:
        if streams is None:
            streams, t = new_mesh(h, p * 0.001, t, uv, n)
        else:
            q = np.rint((p * 0.001 - origin) / sc * 32767.0)
            assert abs(q).max() <= 32767
            streams[0] = np.column_stack((q, np.full(len(p), 32767))).astype("<i2").tobytes()
        chunks.append((template, (streams, t)))
        slots.append(key)
        assert key not in uses or uses[key] == link
        uses[key] = link
    if i in cans and not inside:
        uses["invisible"] = materials["invisible"]
    cn = lambda key: {"$type": "CName", "$storage": "string", "$value": key}
    slot0 = o["materialEntries"][0]
    ref0 = o["externalMaterials"][0]
    o["externalMaterials"] = []
    o["materialEntries"] = []
    for index, (key, value) in enumerate(uses.items()):
        ref = copy.deepcopy(ref0)
        ref["DepotPath"]["$value"] = value
        o["externalMaterials"].append(ref)
        slot = copy.deepcopy(slot0)
        slot.update(index=index, name=cn(key), isLocalInstance=0)
        o["materialEntries"].append(slot)
    for ap in o["appearances"]:
        state = ap["Data"]["name"]["$value"]
        hide = "seal" if state == "open" else "tab"
        ap["Data"]["chunkMaterials"] = [cn("invisible" if k == hide and i in cans else k) for k in slots]
    finish(name, doc, chunks)
    write(name, doc)
    return [e[0] for e in entries]


if __name__ == "__main__":
    materials()
    manifest = {}
    for stri in sys.argv[2:] or generated:
        i = int(stri)
        with np.load(D / "original" / (stri + ".npz")) as a:
            geo = dict(a)
        liq = None
        if stri in profiles:
            with np.load(D / "volumes" / (stri + ".npz")) as a:
                liq = dict(a)
        for inside, files in [(False, cat[i - 59]["meshes"]), (True, fl[stri]["stages"])]:
            for stage, name in enumerate(files):
                if name in manifest:
                    continue
                manifest[name] = package(i, name, stage, geo, liq, inside)
    (D / "manifest.json").write_text(json.dumps(manifest))
    print("Built", len(manifest))
