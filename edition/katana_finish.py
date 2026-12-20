"""Generate the r168 curved edge and stain masks with the port's vertex layout.

Run WolvenKit.CLI convert serialize on a copy of hybrid.mesh. Pass that JSON
and the requested finish.mesh.json here, then convert deserialize the result.
Requires Python 3.11 or newer. All dimensions below are metres.
"""
import base64
import hashlib
import json
import math
import random
import struct
import sys
from copy import deepcopy
from pathlib import Path


def name(s):
    return {"$type": "CName", "$storage": "string", "$value": s}


def glow(red, green, blue, strength):
    # Same steady close-range shader as the port's VR markers.
    rgb = dict(Red=red, Green=green, Blue=blue, Alpha=255)
    return {
        "$type": "CMaterialInstance",
        "audioTag": name("None"),
        "baseMaterial": {"DepotPath": {"$type": "ResourcePath", "$storage": "string",
                          "$value": r"base\materials\loot_drop_highlight.mt"}, "Flags": "Default"},
        "cookingPlatform": "PLATFORM_PC", "enableMask": 1,
        "metadata": None, "resourceVersion": 4,
        "values": [
            {"$type": "Color", "HighlightColor": {"$type": "Color", **rgb}},
            {"$type": "Float", "HighlightIntensity": strength*1.5},
            {"$type": "Float", "SolidBlendingDistanceStart": 0},
            {"$type": "Float", "SolidBlendingDistanceEnd": .01},
        ],
    }


# Six contiguous isotherms per stage. The last two go incandescent only
# near the point, leaving a cooler red core towards the guard.
PALETTE = [
    (132, 8, 3, .15), (178, 10, 2, .26), (223, 14, 2, .44),
    (233, 12, 1, .56), (240, 11, 1, .73), (245, 11, 2, .94),
    (252, 12, 2, 1.20), (254, 14, 2, 1.60), (255, 33, 2, 2.10),
    (255, 66, 3, 2.54), (255, 120, 15, 3.10), (255, 178, 45, 3.64),
    (255, 232, 145, 3.86),
]


def build(doc):
    root = doc["Data"]["RootChunk"]
    render = root["renderResourceBlob"]["Data"]
    header = render["header"]
    template = header["renderChunkInfos"][1]
    topology = header["topology"][1]
    vb, ib, chunks, names = bytearray(), bytearray(), [], []
    root["externalMaterials"] = [root["externalMaterials"][1]]
    assert root["externalMaterials"][0]["DepotPath"]["$value"].endswith("matte.mi")
    root["localMaterialBuffer"]["materials"] = [glow(*h) for h in PALETTE]
    root["materialEntries"] = []
    off, scale = (0, -.02, .46), (.011, .05, .45)
    for j, k in enumerate("XYZ"):
        header["quantizationOffset"][k] = off[j]
        header["quantizationScale"][k] = scale[j]
        root["boundingBox"]["Min"][k] = off[j] - scale[j]
        root["boundingBox"]["Max"][k] = off[j] + scale[j]

    def point(t, side, u, extra):
        # A curved spine and a bevel converging in the last nine centimetres.
        z = .064 + t * .809
        point_taper = math.sqrt(max(.0001, min(1., (1.-t)*9.)))
        mid = -.0375*t*t
        half = (.0171 - .0025*t) * point_taper
        x = (.00465 + .0014*(1.-abs(u)) + extra) * point_taper
        return side*x, mid + half*u, z

    def emit(level):
        hot = level >= 3
        names.append(name(("heat" if hot else "stain") + str(level)))
        stage, band = divmod(max(0, level-3), 6)
        root["materialEntries"].append({"$type": "CMeshMaterialEntry", "index": stage + band,
                                        "isLocalInstance": int(hot), "name": names[-1]})
        positions, tex, normals = bytearray(), bytearray(), bytearray()
        rand = random.Random(3356)
        def vertex(pos, side, shade):
            xyz = [round((v-o)*32767/s) for v,o,s in zip(pos,off,scale)]
            positions.extend(struct.pack("<4h", *xyz, 32767))
            i,j = [(29,13),(14,1),(20,2)][shade]
            tex.extend(struct.pack("<2e", (i+.5)/32, 1-(j+.5)/32))
            normals.extend(struct.pack("<II", (1<<30) + (512<<20) + (512<<10) + (1023 if side>0 else 0),
                                       (1023<<20) + (512<<10) + 512))

        def patch(a,b,side,shade,extra):
            v = [point(t,side,u,extra) for t,u in (a[:2],b[:2],b[::2],a[::2])]
            for idx in ((0,1,2,2,3,0) if side>0 else (2,1,0,0,3,2)):
                vertex(v[idx],side,shade)

        for side in (-1,1):
            if hot:
                # Each neighbouring strip shares both boundary curves and
                # subdivision points. The glow wraps both faces of the bevel.
                start = .53 - .073*stage
                prev = None
                for j in range(97):
                    p = j/96
                    t = start + (1.-start)*p
                    rim = 1.015
                    width = (.75 + .177*stage)*(.39+.61*math.sqrt(p))
                    width *= min(1.,.06+9*p)
                    width *= 1.+.019*math.sin(39*t)+.012*math.sin(77*t)
                    # More of the hot zones appear as the steel narrows at the tip.
                    def boundary(k):
                        radius = max(0.,min(1.,(k - 1.85*p)/(2.85+1.30*p)))
                        return rim-width*(1.-radius)
                    row = (t,boundary(band),boundary(band+1))
                    if prev and (row[1]<row[2] or prev[1]<prev[2]):
                        patch(prev,row,side,1,0.)
                    prev = row
            else:
                # Nested groups of tapered streaks, stable across drying levels.
                for i in range((18,43,72)[level]):
                    t = rand.uniform(.12,.94)
                    centre = rand.uniform(-.6,.68)
                    radius = rand.uniform(.025,.215)
                    length = rand.uniform(.006,.078)
                    a = (t,centre,centre+.005)
                    b = (t+length*.3,centre-radius,centre+radius)
                    end = min(.985,t+length)
                    c = (end,centre+.12,centre+.13)
                    for l,r in [(a,b),(b,c)]:
                        patch(l,r,side,i%3,.0004 + i*.000002)
        count = len(positions)//8
        chunk = deepcopy(template)
        offsets = chunk["chunkVertices"]["byteOffsets"]["Elements"]
        for i, stream in enumerate([positions,tex,normals,bytes(count*8)]):
            vb.extend(bytes(-len(vb)%16))
            offsets[i] = len(vb)
            vb.extend(stream)
        ib.extend(bytes(-len(ib)%4))
        chunk["chunkIndices"]["teOffset"] = len(ib)
        ib.extend(struct.pack("<"+"H"*count,*range(count)))
        chunk["numVertices"] = chunk["numIndices"] = count
        chunks.append(chunk)

    for i in range(3 + 8*6):
        emit(i)
    root["appearances"][0]["Data"]["chunkMaterials"] = names
    header["renderChunkInfos"] = chunks
    header["topology"] = [deepcopy(topology) for _ in chunks]
    header["vertexBufferSize"] = len(vb)
    vb.extend(bytes(-len(vb)%1024))
    header["indexBufferOffset"] = len(vb)
    header["indexBufferSize"] = len(ib)
    render["renderBuffer"]["Bytes"] = base64.b64encode(vb+ib).decode()
    root["geometryHash"] = str(int.from_bytes(hashlib.sha256(vb+ib).digest()[:8], "little"))
    return doc


if __name__ == "__main__":
    source, out = map(Path, sys.argv[1:])
    out.write_text(json.dumps(build(json.loads(source.read_bytes()))), encoding="utf8")
