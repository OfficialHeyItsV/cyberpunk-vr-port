"""Build private two-sided copies of open food surfaces from local resources.

Only the held-prop loader uses these paths. Never replace a base depot path.
Closed solids, double walls, transparent materials and decals keep their draw order.
"""
import base64
import collections
import hashlib
import json
from pathlib import Path
import re
import shutil
import struct


def backs(stream, stride, triangles):
    # Weld quantized XYZ to detect UV splits without changing the original vertices.
    positions = [stream[i:i+6] for i in range(0, len(stream), stride)]
    faces, edges = {}, collections.Counter()
    for tri in triangles:
        a, b, c = (positions[i] for i in tri)
        if len({a, b, c}) != 3:
            continue
        key = (tuple(sorted((a, b, c))), (a < b) ^ (b < c) ^ (c < a))
        if key in faces:
            continue
        faces[key] = tri
        for u, v in ((a, b), (b, c), (c, a)):
            edges[tuple(sorted((u, v)))] += 1
    if 1 not in edges.values():
        return []
    return [tri[::-1] for (key, winding), tri in faces.items() if (key, not winding) not in faces]


def convert(doc, name):
    obj = doc["Data"]["RootChunk"]
    blob = obj["renderResourceBlob"]["Data"]
    h = blob["header"]
    buf = base64.b64decode(blob["renderBuffer"]["Bytes"])
    vb, ib = bytearray(), bytearray()
    mats = [a["Data"]["chunkMaterials"] for a in obj["appearances"]]
    baseline = h["indexBufferOffset"]
    added = 0
    for slot, c in enumerate(h["renderChunkInfos"]):
        v, i = c["chunkVertices"], c["chunkIndices"]
        offsets = v["byteOffsets"]["Elements"]
        strides = v["vertexLayout"]["slotStrides"]["Elements"][:4]
        assert strides[0] in [8, 16, 24] and strides[1:] == [4, 8, 8]
        count = c["numVertices"]
        streams = [buf[a:a+count*b] for a, b in zip(offsets, strides)]
        start = baseline + i["teOffset"]
        faces = buf[start:start+2*c["numIndices"]]
        looks = " ".join(str(appearance[slot]["$value"]) for appearance in mats if slot < len(appearance)).lower()
        extra = []
        # Stock bottle body materials are often named only for their tint.
        bottle = "glass" in name or "bottle" in name
        trim = re.search("cap|stopper|label|metal|foil|paper|print|sticker|cork|spice", looks)
        if looks and (not bottle or trim) and not re.search("glass|fluid|liquid|decal|window|interior|exterior|brine|translucent|ice_cube", looks):
            extra = backs(streams[0], strides[0], struct.iter_unpack("<HHH", faces))
        added += len(extra)
        remap = {}
        for tri in extra:
            for ix in tri:
                remap.setdefault(ix, count + len(remap))
        assert count + len(remap) < 65536
        for j, (data, step) in enumerate(zip(streams, strides)):
            vb.extend(bytes(-len(vb) % 16))
            offsets[j] = len(vb)
            vb.extend(data)
            for ix in remap:
                copy = data[ix*step:(ix+1)*step]
                if j == 2:
                    normal, tangent = struct.unpack("<II", copy)
                    copy = struct.pack("<II", normal ^ 0x3fffffff, tangent ^ 0xc0000000)
                vb.extend(copy)
        c["numVertices"] += len(remap)
        c["numIndices"] += 3 * len(extra)
        ib.extend(bytes(-len(ib) % 4))
        i["teOffset"] = len(ib)
        ib.extend(faces)
        for a, b, d in extra:
            ib.extend(struct.pack("<HHH", remap[a], remap[b], remap[d]))
    if added:
        h["vertexBufferSize"] = len(vb)
        vb.extend(bytes(-len(vb) % 1024))
        h["indexBufferOffset"] = len(vb)
        h["indexBufferSize"] = len(ib)
        vb.extend(ib)
        blob["renderBuffer"]["Bytes"] = base64.b64encode(vb).decode()
        obj["geometryHash"] = str(int.from_bytes(hashlib.sha256(vb + name.encode()).digest()[:8], "little"))
        doc["Header"]["ArchiveFileName"] = "betapatch\\vr_hand\\" + name
    return added


def make_hands(tool, game, tmp, core, wk):
    paths = json.loads(Path(__file__).with_name("held-surfaces.json").read_bytes())
    work = tmp / "held"
    raw, flat, exported, ready = (work / k for k in ("raw", "flat", "exported", "ready"))
    base = work / "vr_hand_surfaces"
    target = base / "betapatch/vr_hand"
    for folder in [raw, flat, exported, ready, target]:
        folder.mkdir(parents=True)
    archives = core / "archive/pc/mod"
    sources = [game / "archive/pc/content/basegame_3_nightcity.archive"]
    for x in ["eaten", "pics"]:
        sources.append(archives / f"betapatch_vr_food_{x}.archive")
    for src in sources:
        wanted = [Path(k).name for k in paths if (k.startswith("base") == src.name.startswith("basegame"))]
        pat = r"(^|[\\/])(" + "|".join(map(re.escape, wanted)) + ")$"
        wk(tool, "unbundle", src, "-o", raw, "-r", pat)
    for k in paths:
        shutil.copyfile(raw / k, flat / Path(k).name)
    wk(tool, "convert", "serialize", flat, "-o", exported)
    for k, expected in paths.items():
        name = Path(k).name
        filename = name + ".json"
        data = json.loads((exported / filename).read_bytes())
        if convert(data, name) != expected:
            raise SystemExit(f"Changed surface topology in {name}")
        (ready / filename).write_bytes(json.dumps(data, separators=(",", ":")).encode())
    wk(tool, "convert", "deserialize", ready, "-o", target)
    if {f.name for f in target.iterdir()} != {Path(k).name for k in paths}:
        raise SystemExit("Missing held prop")
    wk(tool, "pack", base, "-o", archives)
    if not (archives / "vr_hand_surfaces.archive").is_file():
        raise SystemExit("Missing private hand archive")
