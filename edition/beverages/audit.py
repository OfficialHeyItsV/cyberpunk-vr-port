"""Inspect CR2W data read back by WolvenKit after cooking."""

from pathlib import Path
import sys, json, numpy as np, base64, hashlib
from surface import root, unpack

D = Path(sys.argv[1])
read = lambda p: json.loads(p.read_bytes())
generated = read(D / "parts.json")
profiles = read(D / "profiles.json")
fl = read(Path("edition/fluids.json"))
cat = read(Path("edition/catalog.json"))
manifest = read(D / "manifest.json")
C = dict(items=0, meshes=0, liquids=0, parts=0, max_error=0.0, max_radius_error_mm=0.0)


def mesh(name):
    raw = read(D / "read-models" / (name + ".json"))
    o, b, h, B = root(raw)
    slots = {
        s["name"]["$value"]: o["externalMaterials"][s["index"]]["DepotPath"]["$value"]
        for s in o["materialEntries"]
    }
    chunks = h["renderChunkInfos"]
    assert len(chunks) <= 64 and len(B) >= h["indexBufferOffset"] + h["indexBufferSize"]
    for a in o["appearances"]:
        tags = [v["$value"] for v in a["Data"]["chunkMaterials"]]
        assert len(tags) == len(chunks) and all(t in slots for t in tags)
        if a["Data"]["name"]["$value"] == "open":
            assert tags == ["label", "alloy", "invisible", "tab"]
    cname = [v["$value"] for v in o["appearances"][0]["Data"]["chunkMaterials"]]
    sc, off = [np.array([h[k][t] for t in "XYZ"]) for k in ("quantizationScale", "quantizationOffset")]
    assert all(sc > 0) and np.isfinite(off).all()
    C["meshes"] += 1
    for j, (n, c) in enumerate(zip(cname, chunks)):
        s, t = unpack(c, B, h)
        p = (np.frombuffer(s[0], "<i2").reshape(-1, 4)[:, :3] / 32767 * sc + off) * 1000
        assert t.size > 0 and t.max() < len(p) and np.isfinite(np.frombuffer(s[1], "<f2")).all()
        assert len(p) == c["numVertices"] and t.size == c["numIndices"]
        C["parts"] += 1
        yield n, p, t.astype(int), slots[n]


for k, made in generated.items():
    i = int(k)
    row = cat[i - 59]
    C["items"] += 1
    for stage, name in enumerate(row["meshes"]):
        parts = list(mesh(name))
        tags = [k for k, *_ in parts]
        if "alloy" in made:
            assert tags == ["label", "alloy", "seal", "invisible"]
        if "label" in made:
            hits = [(p, t, material) for n, p, t, material in parts if n == "label"]
            assert len(hits) == 1 and hits[0][2].endswith(f"brew_{i:03}.mi")
        if "glass" in made:
            n, p, t, _ = next(e for e in parts if e[0] == "glass")
            # No plug at the mouth, including the actual triangle centroids.
            mouth = p[:, 2].max()
            near = p[t].mean(1)
            near = near[near[:, 2] >= mouth - 4.0]
            assert np.hypot(*near[:, :2].T).min() > 6.0, (i, stage)
    if k in profiles:
        z, r = np.array(profiles[k]).T
        with np.load(D / "volumes" / (k + ".npz")) as model:
            total = float(model["total"])
    for stage, name in enumerate(fl[k]["stages"]):
        if name in fl[k]["stages"][:stage]:
            continue
        parts = list(mesh(name))
        first = fl[k]["first"][stage]
        assert [j for j, e in enumerate(parts) if e[0].startswith("fluid")] == list(range(first, first + 50)), (
            i,
            stage,
        )
        if k not in profiles:
            continue
        target = fl[k]["volumes"][0 if i in (112, 114, 117) else stage]
        for n, p, t, _ in parts[first : first + 50]:
            assert p[:, 2].max() <= z.max() + 0.015 and p[:, 2].min() >= z.min() - 0.015
            d = np.hypot(*p[:, :2].T) - np.interp(p[:, 2], z, r)
            assert d.max() < 0.05, (i, d.max())
            C["max_radius_error_mm"] = max(C["max_radius_error_mm"], float(d.max()))
            a, b, c = p[t[:, ::-1]].transpose(1, 0, 2)
            vol = np.einsum("ij,ij->", a, np.cross(b, c)) / 6.0
            err = abs(vol / total - target)
            assert err < 0.0008, (i, stage, vol, total, target)
            C["max_error"] = max(C["max_error"], float(err))
            C["liquids"] += 1
assert C["meshes"] == len(manifest) and C["items"] == 38


# Independently compare each fill envelope against the Blender exterior.
# Evaluate the union of both profiles' breakpoints. Between breakpoints the
# difference is linear. Use the inscribed polygon radius for a conservative
# bound even between vertices or in the trough of a fluted wall.
def rings(points, n):
    points = points.reshape(-1, n + 1, 3)
    radius = np.linalg.norm(points[:, :, :2], axis=2).min(axis=1) * np.cos(np.pi / n)
    return np.stack([points[:, 0, 2], radius], axis=1)


clearance = {}
for key, profile in profiles.items():
    with np.load(D / "original" / (key + ".npz")) as pieces:
        if "alloy" in generated[key]:
            # Skip the recessed underside and stop before the rolled rim.
            neon = int(key) in (72, 74, 169)
            first = 4
            last = 32 if neon else 26
            body = rings(pieces["alloy_v"][129 * first : 129 * last], 128)
        elif "glass" in generated[key]:
            count = 192 if "inner" in generated[key] else 128
            body = rings(pieces["glass_v"], count)[3:]
        else:
            body = rings(pieces["label_v"], 128)[3:]
    body = body[: np.argmax(body[:, 0]) + 1]
    outside, radius = body.T
    height, fluid_radius = np.array(profile).T
    assert np.all(np.diff(outside) >= 0)
    assert outside[0] <= height[0] < height[-1] <= outside[-1]
    stations = np.unique(np.r_[height, np.clip(outside, height[0], height[-1])])
    delta = np.interp(stations, outside, radius) - np.interp(stations, height, fluid_radius)
    clearance[key] = float(delta.min())
    assert delta.min() > 0.1 + C["max_radius_error_mm"], (key, delta.min())
C["min_wall_clearance_mm"] = min(clearance.values())
(D / "wall-clearance.json").write_text(json.dumps(clearance, indent=2))
print(C)
(D / "geometry-results.json").write_text(json.dumps(C, indent=2))
