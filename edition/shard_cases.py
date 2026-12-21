"""Build physical shard cases from original relief geometry and the base box rig.

Offline only. Install shapely >= 2.1 in a build environment. Run this with the
path to WolvenKit.CLI, the original r175 vrshardbox.archive and an empty output
directory. Only the new archive goes into the mod. Dimensions below are mm.
"""
import json
import math
import shutil
import struct
import subprocess
import sys
from pathlib import Path

from shapely import LineString, Point, Polygon, box, constrained_delaunay_triangles, union_all
from shapely.affinity import rotate, scale, translate

# Keys are the case codes returned by PlayerPuppet.VRShardCase.
RED = (241, 49, 43)
COLORS = {
    "message": (73, 206, 255), "encrypted": (202, 121, 255), "money": (255, 182, 45),
    "perk": RED, "attribute": RED, "solo": RED, "headhunter": RED,
    "netrunner": RED, "engineer": RED, "shinobi": RED,
    "cyberware": (255, 104, 57), "carry": (13, 236, 231), "training": (163, 243, 70),
}


def disk(x, y, r):
    return Point(x, y).buffer(r, quad_segs=12)


def panel(x, y, width, height, radius):
    a, b = width / 2 - radius, height / 2 - radius
    return box(x-a, y-b, x+a, y+b).buffer(radius, quad_segs=8)


def path(width, *points):
    return LineString(points).buffer(width / 2, cap_style="round", join_style="round", quad_segs=5)


def turn(geom, angle):
    return rotate(geom, angle, origin=(0, 0))


def emblem(key):
    # A separate silhouette for each profession, readable at arm's length.
    if key == "carry":
        handle = disk(0, 5, 3.5) - disk(0, 5, 1.75)
        weight = Polygon([(-6, 4), (6, 4), (9, -7), (-9, -7)])
        plus = path(1.65, (-9, 5), (-9, 11)) | path(1.65, (-12, 8), (-6, 8))
        return weight | handle | plus
    if key == "engineer":
        gear = disk(0, 0, 8.4)
        for i in range(12):
            gear |= turn(Polygon([(-1.6, 8), (-1.05, 10.3), (1.05, 10.3), (1.6, 8)]), 30*i)
        return (gear - disk(0, 0, 5.4)) | (disk(0, 0, 4.8) - disk(0, 0, 4.1))
    if key == "solo":
        # The thumb crosses the curled fingers. Keep a gap between it and the palm.
        fingers = [panel(x, y, w, h, 3) for x, y, w, h in [
            (-17, 12, 8, 17), (-6, 15, 9, 20), (5, 16, 8.5, 18), (15, 14, 8, 14)]]
        palm = Polygon([(-21, 3), (-14, -1), (-11, 3), (-2, 2), (-1, -6),
                        (5, -10), (1, -3), (3, 3), (12, 4), (20, 0), (18, -12),
                        (11, -20), (-14, -20), (-23, -9)])
        thumb = Polygon([(24, -6), (26, 1), (21, 6), (6, 6), (3, 3), (6, 0),
                         (14, -1), (14, -4), (6, -5), (10, -13), (16, -16)])
        hand = union_all(fingers + [palm - thumb.buffer(2.4), thumb])
        cuff = Polygon([(-14, -23), (12, -23), (15, -38), (-15, -38)])
        cuff -= box(-6, -39, -3, -22) | path(2.6, (2, -28), (8, -28))
        fist = translate(turn(hand | cuff, 31), 7, -7)
        burst = Polygon([(-22, -42), (-21, -27), (-46, -31), (-30, -10), (-54, -2),
                         (-27, 5), (-48, 34), (-13, 21), (0, 51), (7, 25), (39, 39),
                         (28, 14), (53, 10), (35, -3), (48, -18), (25, -15)])
        shock = (burst - burst.buffer(-2.45, join_style="mitre")) - fist.buffer(5)
        sparks = [turn(Polygon([(-3, 34), (0, 44), (3, 36), (0, 31)]), a) for a in (-21, 24)]
        return union_all([fist, shock, *sparks])
    if key == "netrunner":
        frame = Polygon([(0, 54), (47, 27), (47, -27), (0, -54), (-47, -27), (-47, 27)])
        frame -= frame.buffer(-4, join_style="mitre")
        # Mirrored traces and plated holes flank the split ICE glyph.
        pads = [disk(x, y, r) - disk(x, y, r-3.4) for x, y, r in
                [(22, 13, 7), (22, -13, 7), (36, 0, 6.5)]]
        bus = union_all(pads + [box(20, -7, 24, 7)])
        core = Polygon([(-12, -34), (-12, 34), (12, 34), (12, -34)])
        core -= union_all([
            path(3.2, (-7, 29), (-7, 19), (-2, 14), (-2, -10), (-7, -15), (-7, -29)),
            path(3.2, (-7, 10), (-7, -7)),
            path(3.2, (-1, 29), (6, 29), (6, 16), (3, 13), (3, -15), (7, -19), (7, -29)),
            path(3.2, (-1, 23), (-1, 20)), path(3.2, (-1, -18), (-1, -29))])
        return frame | bus | turn(bus, 180) | core
    if key == "shinobi":
        # The hood, tied band and crossed sword grips form a single ninja silhouette.
        hood = scale(disk(0, 19, 26), 1, 1.09, origin=(0, 19)) | Polygon([
            (-24, 12), (24, 12), (21, -3), (14, -14), (0, -22), (-14, -14), (-21, -3)])
        slit = Polygon([(-23, 19), (0, 16), (23, 19), (20, 8), (10, 4), (0, 8), (-10, 4), (-20, 8)])
        eye = Polygon([(6, 10), (18, 15), (15, 10), (11, 9)])
        hood = (hood - slit) | eye | scale(eye, xfact=-1, origin=(0, 0))
        hood -= path(3, (-27, 31), (0, 33), (27, 31))
        band = Polygon([(-29, 28), (0, 31), (29, 28), (27, 22), (0, 20), (-27, 22)])
        tails = Polygon([(-26, 27), (-42, 40), (-54, 40), (-64, 47), (-59, 35),
                         (-49, 30), (-38, 30), (-46, 26), (-56, 27), (-48, 20), (-40, 19), (-26, 23)])
        collar = Polygon([(-25, -5), (0, -21), (25, -5), (24, -16), (47, -30), (51, -40),
                          (32, -50), (0, -58), (-32, -50), (-51, -40), (-47, -30), (-24, -16)])
        collar -= path(3.5, (-22, -15), (0, -29), (22, -15)) | path(3.5, (1, -28), (-12, -43))
        collar -= Polygon([(-18, -22), (-2, -32), (-7, -37)])
        grip = panel(0, 0, 12, 37, 2) | panel(0, -14, 25, 4, 1.6)
        for y in (-6, 2, 10):
            grip -= translate(turn(box(-2, -2, 2, 2), 45), 0, y)
        grip = translate(turn(grip, -41), 46, -4)
        swords = grip | scale(grip, xfact=-1, origin=(0, 0))
        return union_all([hood, band, tails, collar, swords])
    if key == "headhunter":
        # Cut the sight lines out of the silhouette so the reticle reads in one ink.
        scalp = scale(disk(0, 5, 19), 1, 1.06, origin=(0, 5))
        jaw = Polygon([(-19, 4), (19, 4), (16, -12), (6, -20), (0, -22), (-6, -20), (-16, -12)])
        ears = panel(-18, -4, 6, 12, 2.5) | panel(18, -4, 6, 12, 2.5)
        shoulders = Polygon([(-9, -16), (9, -16), (9, -29), (36, -38), (42, -45),
                            (44, -55), (-44, -55), (-42, -45), (-36, -38), (-9, -29)])
        silhouette = scalp | jaw | ears | shoulders
        scope = disk(0, 0, 37) - disk(0, 0, 32)
        for angle in range(0, 360, 90):
            scope |= turn(box(-2.25, 12, 2.25, 48), angle)
        scope |= disk(0, 0, 4)
        return (silhouette - scope.buffer(2.85)) | scope
    if key == "perk":
        rim = box(-7.9, -7.9, 7.9, 7.9) - box(-6.85, -6.85, 6.85, 6.85)
        track = path(1.15, (-5, 2.3), (-5, 5), (1, 5), (1, 2), (5, 2), (5, 5), (3.7, 5))
        track |= path(1.15, (-5, -.25), (-2.35, -.25), (-2.35, 2.5))
        return turn(rim | track | turn(track, 180) | disk(0, 0, .85), 45)
    if key == "attribute":
        ring = turn(box(-7, -7, 7, 7) - box(-6, -6, 6, 6), 45)
        return ring | box(-4.7, -1.1, 4.7, 1.1) | box(-1.1, -4.7, 1.1, 4.7)
    if key == "cyberware":
        chip = panel(0, 0, 13, 16, 1.5)
        for y in [-5, -2.5, 0, 2.5, 5]:
            chip |= box(-9.2, y-.55, 9.2, y+.55)
        chip -= panel(0, 0, 10.5, 13.5, .9)
        bolt = Polygon([(-3, -.7), (1.1, 5.6), (3.6, 5.6), (.4, 1), (3.3, 1),
                        (-2.3, -5.8), (-.65, -.7)])
        return turn(chip | bolt, -24)
    if key == "training":
        half = Polygon([(-9, 5.6), (-8.4, 6.6), (-1, 4.4), (-1, -7), (-9, -4.75)])
        for y in [2, -.2, -2.4]:
            half -= path(.76, (-7.4, y+1.5), (-2.6, y))
        return half | scale(half, xfact=-1, origin=(0, 0)) | path(1.25, (-4, 8), (0, 6.8), (4, 8))
    if key == "money":
        coin = disk(0, 0, 10.4) - disk(0, 0, 9.4)
        mark = path(1.6, (4.4, 4.6), (-2.8, 4.6), (-4.4, 3), (-4.4, -3), (-2.8, -4.6), (4.4, -4.6))
        mark |= path(1.6, (-6.3, 0), (5.2, 0))
        for y in [-5.5, 5.5]:
            mark |= box(-1.6, y-1.4, -.5, y+1.4) | box(.9, y-1.4, 2, y+1.4)
        return coin | mark
    if key == "encrypted":
        loop = (disk(0, 4, 5.6) - disk(0, 4, 3.8)) & box(-7, 4, 7, 11)
        loop |= box(-5.6, 1, -3.8, 4.05) | box(3.8, 1, 5.6, 4.05)
        return (panel(0, -3, 15, 11, 1.4) | loop) - (disk(0, -2, 1.65) | box(-.85, -6, .85, -2))
    if key == "message":
        mail = panel(0, 0, 20, 14, 1.4)
        return mail - mail.buffer(-1.2) | path(1.35, (-9, 5.6), (0, -.85), (9, 5.6))
    raise ValueError(key)

def shell(key):
    # Preserve the grasp, protruding sleeve and collision dimensions of the base case.
    yield 0, panel(0, 0, 50, 70, 5.2), -7, 7
    yield 2, panel(0, 50, 37, 60, 2.5), -4, 2
    yield 0, panel(0, 55, 10, 40, .9), 1.9, 2.25
    yield 0, panel(0, 70, 18, 7, .7), 2.2, 2.46
    yield 2, panel(0, 70, 15, 3.8, .5), 2.43, 2.58
    yield 3, path(.8, (-1.45, 49), (0, 50.5), (1.45, 49)), 2.2, 2.48
    for x in (-7, 7):
        yield 0, path(.57, (x, 64), (x, 55), (x*.82, 53)), 1.85, 2.11
    for x in (-3, -1, 1, 3):
        yield 1, box(x-.36, 56, x+.36, 63), 2.2, 2.42
    rim = panel(0, 0, 46, 66, 4.5)
    yield 3, rim-rim.buffer(-.78), 6.9, 7.15
    yield 1, panel(0, 0, 43.5, 63.5, 3.4), 6.92, 7.33
    yield 0, panel(0, 0, 41.5, 61.5, 2.8), 7.31, 7.42
    art = emblem(key)
    x0, y0, x1, y1 = art.bounds
    size = min(31/(x1-x0), 39/(y1-y0))
    art = scale(translate(art, -(x0+x1)/2, -(y0+y1)/2), size, size, origin=(0, 0))
    yield 3, art, 7.39, 7.65
    # Thin registration rails, status lamps, latch and contact pads on the reverse.
    yield 1, box(-16, 25, 16, 25.5) | box(-16, -25.5, 16, -25), 7.41, 7.55
    for x in (-15, -12.5, -10):
        yield 3, box(x, -28.2, x+1.4, -26.7), 7.4, 7.57
    yield 3, Polygon([(11, -28.4), (16, -27.2), (11, -26)]), 7.4, 7.59
    yield 1, panel(0, -1, 42, 60, 2), -7.26, -6.9
    yield 0, panel(0, 3, 39, 46, 1.8), -7.42, -7.2
    yield 3, translate(scale(art, -.54, .54, origin=(0, 0)), 0, 3), -7.59, -7.37
    for x in range(-14, 15, 4):
        yield 0, box(x-1, -28, x+1, -23), -7.39, -7.2


def triangles(shape, z0, z1):
    from shapely import get_parts, orient_polygons, set_precision
    shape = orient_polygons(set_precision(shape, .012))
    for poly in get_parts(shape):
        if poly.geom_type != "Polygon" or poly.area < .002:
            continue
        for face in get_parts(orient_polygons(constrained_delaunay_triangles(poly))):
            a, b, c = list(face.exterior.coords)[:3]
            yield (0, 0, 1), (*a, z1), (*b, z1), (*c, z1)
            yield (0, 0, -1), (*a, z0), (*c, z0), (*b, z0)
        for loop in [poly.exterior, *poly.interiors]:
            for a, b in zip(loop.coords, list(loop.coords)[1:]):
                dx, dy = b[0]-a[0], b[1]-a[1]
                length = math.hypot(dx, dy)
                normal = (dy/length, -dx/length, 0)
                yield normal, (*a, z0), (*b, z0), (*b, z1)
                yield normal, (*a, z0), (*b, z1), (*a, z1)


def glb(key, dest):
    # WolvenKit imports each named glTF mesh as a material chunk, in this order.
    groups = [[], [], [], []]
    for slot, geom, z0, z1 in shell(key):
        groups[slot].extend(triangles(geom, z0, z1))
    views, accessors, meshes, nodes, materials = [], [], [], [], []
    buffer = bytearray()

    def add(values, width, indices=False):
        data = struct.pack("<%d%s" % (len(values)*width, "I" if indices else "f"),
                           *(v for vector in values for v in vector))
        view = {"buffer": 0, "byteOffset": len(buffer), "byteLength": len(data),
                "target": 34963 if indices else 34962}
        accessor = {"bufferView": len(views), "componentType": 5125 if indices else 5126,
                    "type": "SCALAR" if indices else "VEC"+str(width), "count": len(values)}
        if width == 3:
            accessor.update(min=list(map(min, zip(*values))), max=list(map(max, zip(*values))))
        buffer.extend(data)
        views.append(view)
        accessors.append(accessor)
        return len(accessors)-1

    for slot, group in enumerate(groups):
        points, normals, tangents, uv, order = [], [], [], [], []
        lookup = {}
        for (nx, ny, nz), *corners in group:
            for x, y, z in corners:
                vertex = (x, y, z, nx, ny, nz)
                if vertex not in lookup:
                    lookup[vertex] = len(points)
                    points.append((x*.001, z*.001, -y*.001))
                    normals.append((nx, nz, -ny))
                    tangents.append((1, 0, 0, 1) if nz else (-ny, 0, -nx, 1))
                    uv.append((x/50+.5, y/120+.3))
                order.append((lookup[vertex],))
        assert 0 < len(points) < 65535
        attrs = dict(POSITION=add(points, 3), NORMAL=add(normals, 3),
                     TANGENT=add(tangents, 4), TEXCOORD_0=add(uv, 2))
        name = "submesh_%02d_LOD_1" % slot
        mats = ["case_body", "case_face", "sleeve", "trim_red"]
        materials.append({"name": mats[slot]})
        nodes.append(dict(name=name, mesh=slot))
        meshes.append(dict(name=name, primitives=[dict(attributes=attrs, indices=add(order, 1, True), material=slot)]))
    doc = dict(asset={"version": "2.0"}, scene=0, scenes=[dict(nodes=list(range(4)))],
               nodes=nodes, meshes=meshes, materials=materials, buffers=[dict(byteLength=len(buffer))],
               bufferViews=views, accessors=accessors)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    dest.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, len(header)+len(buffer)+28,
                                 len(header), b"JSON") + header + struct.pack("<I4s", len(buffer), b"BIN\0") + buffer)


def paint(root, color):
    assert len(root["renderResourceBlob"]["Data"]["header"]["renderChunkInfos"]) == 4
    slots = [m["name"]["$value"] for m in root["materialEntries"]]
    assert slots == ["case_body", "case_face", "sleeve", "trim_red"]
    tint = [(c/255)**2.2 for c in color]
    for index, instance in enumerate(root["preloadLocalMaterialInstances"]):
        values = instance["Data"]["values"]
        for row in values:
            if "EmissiveColor" in row:
                row["EmissiveColor"].update(zip(("Red", "Green", "Blue"), color))
            if "EmissiveEV" in row:
                row["EmissiveEV"] = 1.1
            if "BaseColorScale" in row:
                base = [(0.042, .038, .041), (.29, .235, .19),
                        [.016+.39*t for t in tint], [.006+.47*t for t in tint]][index]
                row["BaseColorScale"].update(zip("XYZ", base))


def build(cli, archive, work):
    work.mkdir(parents=True, exist_ok=False)

    def wk(*args):
        run = subprocess.run([cli, *args], capture_output=True, text=True, errors="replace")
        # Some CLI versions return 3 on successful mesh import.
        if run.returncode and not (args[0] == "import" and run.returncode == 3
                                   and f"Imported {len(COLORS)}/{len(COLORS)}" in run.stdout):
            raise RuntimeError(run.stdout[-800:] + run.stderr[-400:])

    raw, models, cooked, package = [work/name for name in ("raw", "models", "cooked", "pack/vrshardbox")]
    depot = Path("base/vrport/shard")
    for path in (raw, models, cooked, package/depot, work/"out", work/"verify"):
        path.mkdir(parents=True)
    wk("unbundle", archive, "-o", raw)
    base = raw/depot
    source = "vrp_shard_box"
    assert len(list(base.glob("*"))) == 3, "use the original r175 archive"
    for original in base.glob("*"):
        shutil.copyfile(original, package/depot/original.name)
    wk("convert", "serialize", base, "-o", raw)
    template = (raw/(source+".ent.json")).read_text(encoding="utf-8-sig")
    for key in COLORS:
        name = source+"_"+key
        glb(key, models/(name+".glb"))
        shutil.copyfile(base/(source+".mesh"), models/(name+".mesh"))
    wk("import", models, "-o", models, "-k")
    wk("convert", "serialize", models, "-o", models, "-w", "*.mesh")
    for key, color in COLORS.items():
        name = source+"_"+key
        mesh = json.loads((models/(name+".mesh.json")).read_bytes())
        paint(mesh["Data"]["RootChunk"], color)
        (cooked/(name+".mesh.json")).write_text(json.dumps(mesh), encoding="utf8")
        assert source+".mesh" in template
        entity = template.replace(source+".mesh", name+".mesh")
        (cooked/(name+".ent.json")).write_text(entity, encoding="utf8")
    wk("convert", "deserialize", cooked, "-o", package/depot)
    files = list((package/depot).glob("*"))
    assert len(files) == 3 + 2*len(COLORS)
    wk("pack", package, "-o", work/"out")
    wk("unbundle", work/"out/vrshardbox.archive", "-o", work/"verify")
    for f in files:
        assert f.read_bytes() == (work/"verify"/depot/f.name).read_bytes()


if __name__ == "__main__":
    build(*map(Path, sys.argv[1:]))
