"""Blender 5.2. Build new vessels in millimetres, with -X as the label and spout axis."""

import bpy, sys, json, math
import numpy as np
from pathlib import Path
from math import cos, sin, tau, pi

dest = Path(sys.argv[sys.argv.index("--") + 1])
bpy.ops.wm.read_factory_settings(use_empty=True)
profiles = {}
spec = {}
steel = (5.5 / 32, 31.5 / 32)
gold = (0.5 / 32, 31.5 / 32)
dark = (11.5 / 32, 31.5 / 32)
light = (12.5 / 32, 31.5 / 32)


def start(i):
    global item, parts
    item = i
    parts = {}


def grid(key, rows, uv=None, flip=False):
    p, t, v = parts.setdefault(key, ([], [], []))
    n = len(rows[0])
    o = len(p)
    for j, row in enumerate(rows):
        assert n == len(row)
        for k, pt in enumerate(row):
            p.append(pt)
            v.append((k / (n - 1), j / (len(rows) - 1)) if uv is None else uv(j, k) if callable(uv) else uv)
            if j * k:
                z = o + j * n + k
                for tri in [(z - n - 1, z - n, z), (z - n - 1, z, z - 1)]:
                    t.append(tri[::-1] if flip else tri)


def lathe(key, profile, uv=steel, n=128, wave=None, flip=False):
    rows = []
    for j, (z, r) in enumerate(profile):
        row = []
        for k in range(n + 1):
            a = tau * k / n
            rad = r + (wave(j, a) if wave else 0)
            row.append((rad * cos(a), rad * sin(a), z))
        rows.append(row)
    grid(key, rows, uv, flip)


def band(key, z0, z1, r0, r1=None):
    lathe(key, [(z0, r0), (z1, r1 or r0)], None)


def rope(key, points, rad, uv):
    pts = np.array(points)
    rows = []
    for j, p in enumerate(pts):
        a = pts[min(j + 1, len(pts) - 1)] - pts[max(j - 1, 0)]
        a /= np.linalg.norm(a)
        b = np.cross([0, 0, 1], a)
        b /= np.linalg.norm(b)
        c = np.cross(a, b)
        rows.append([p + rad * (cos(tau * k / 10) * b + sin(tau * k / 10) * c) for k in range(11)])
    grid(key, rows, uv)


def finish():
    buffers = {}
    collection = bpy.data.collections.new(str(item))
    bpy.context.scene.collection.children.link(collection)
    for name, (verts, tris, uvs) in parts.items():
        mesh = bpy.data.meshes.new(f"{item}_{name}")
        mesh.from_pydata(verts, [], tris)
        mesh.update()
        assert not mesh.validate(), (item, name)
        tex = mesh.uv_layers.new(name="UVMap")
        idx = np.array(tris).ravel()
        tex.data.foreach_set("uv", np.array(uvs, "f")[idx].ravel())
        mesh.polygons.foreach_set("use_smooth", np.ones(len(tris), dtype=bool))
        obj = bpy.data.objects.new(mesh.name, mesh)
        collection.objects.link(obj)
        obj.location = (item % 12 * 136, item // 12 * 135, 0)
        mat = bpy.data.materials.new(mesh.name)
        obj.data.materials.append(mat)
        if name == "label":
            mat.use_nodes = True
            bs = mat.node_tree.nodes.get("Principled BSDF")
            node = mat.node_tree.nodes.new("ShaderNodeTexImage")
            node.image = bpy.data.images.load(str(dest / "labels" / f"brew_{item:03}_d.png"))
            mat.node_tree.links.new(node.outputs["Color"], bs.inputs["Base Color"])
        elif name in ["glass", "inner"]:
            mat.diffuse_color = (0.22, 0.42, 0.52, 0.24)
            mat.use_nodes = True
            bs = mat.node_tree.nodes.get("Principled BSDF")
            bs.inputs["Transmission Weight"].default_value = 0.94
            bs.inputs["Roughness"].default_value = 0.08
        else:
            mat.metallic = 0.8
        buffers[name + "_v"] = np.asarray(verts, "f")
        buffers[name + "_t"] = np.array(tris, dtype="i")
        buffers[name + "_uv"] = np.array(uvs, dtype="f")
    np.savez(dest / "original" / f"{item}.npz", **buffers)
    spec[item] = list(parts)


def ellipse(x, y, a, b, z):
    return [(x + a * cos(tau * j / 96), y + b * sin(tau * j / 96), z) for j in range(97)]


def can(i, r, h):
    start(i)
    neon = i in (72, 74, 169)
    neck = r - 6.2 if not neon else r - 1.8
    edge = neck + 1.4
    z = h - 3.5
    low, high = (34, h - 34) if neon else (10, h - 14)
    bottom = [
        (4.5, 0.1),
        (4.5, r * 0.52),
        (4, r - 10),
        (1.1, r - 8),
        (0, r - 7),
        (0.12, r - 6),
        (1, r - 5),
        (3.8, r - 4.2),
        (6.4, r - 1.9),
        (8, r - 0.48),
        (10, r),
    ]
    top = [
        (h - 14, r),
        (h - 12, r - 0.35),
        (h - 8, neck + 0.3),
        (h - 6, neck - 0.5),
        (h - 3.1, neck - 0.4),
        (h - 2.4, edge - 0.55),
        (h - 1, edge),
        (h - 0.23, edge - 0.45),
        (h, edge - 1.12),
        (h - 0.26, edge - 1.6),
        (h - 2.1, edge - 1.87),
        (z, neck - 2),
        (z - 0.22, neck - 3),
        (z - 0.83, neck - 3.7),
        (z - 0.84, neck - 4.18),
        (z, neck - 4.9),
    ]
    if neon:
        bottom.extend([(32, r), (33, r - 0.42), (low, r)])
        top = [(high, r), (high + 0.7, r - 0.42), (high + 1.5, r)] + top
    lathe("alloy", bottom)
    band("label", low, high, r)
    lathe("alloy", top)
    # The lid is a ring between the circular rim and an eccentric oval.
    x = -14.4
    grid(
        "alloy",
        [
            ellipse(x, 0, 9.3, 7.1, z),
            ellipse(x, 0, 10, 7.9, z + 0.36),
            ellipse(x, 0, 10.8, 8.5, z),
            ellipse(x, 0, 11.1, 8.8, z),
            ellipse(0, 0, neck - 5.12, neck - 5.12, z),
            ellipse(0, 0, neck - 4.9, neck - 4.9, z),
        ],
        light,
        True,
    )
    grid(
        "alloy",
        [ellipse(x, 0, 9.3, 7.1, z), ellipse(x, 0, 9.1, 6.95, z - 1.3), ellipse(x, 0, 9.75, 7.6, z - 1.5)],
        steel,
    )
    # Dark inner liner and recessed floor visible only through the opening.
    lathe("alloy", [(z - 1, neck - 3), (h - 13, r - 1), (10.5, r - 1), (5.0, r - 7), (5.0, 0.05)], dark)
    grid(
        "seal",
        [
            ellipse(x, 0, 0.08, 0.08, z - 0.6),
            ellipse(x, 0, 7.8, 5.6, z - 0.3),
            ellipse(x, 0, 8.2, 6.1, z - 0.12),
            ellipse(x, 0, 9.3, 7.1, z - 0.37),
        ],
        light,
        True,
    )
    # Central rivet, rolled lever loop and punching tongue pivot as one action.
    lathe("alloy", [(z, 2.3), (z + 1.3, 2.4), (z + 1.7, 2), (z + 1.8, 0.04)], steel, 48)
    for part, angle in [("seal", 0.0), ("tab", 0.58)]:

        def pose(row):
            return [
                (a * cos(angle) - c * sin(angle), b, z + 1.04 + a * sin(angle) + c * cos(angle)) for a, b, c in row
            ]

        rows = [
            pose(ellipse(10.8, 0, a, b, c))
            for a, b, c in [
                (6.3, 4, -0.53),
                (6.3, 4, 0.18),
                (6.7, 4.37, 0.63),
                (11.5, 8, 0.63),
                (12.2, 8.4, 0.19),
                (12.2, 8.4, -0.55),
                (6.3, 4, -0.53),
            ]
        ]
        grid(part, rows, steel, True)
        grid(
            part,
            [
                pose(ellipse(-2.6, 0, a, b, c))
                for a, b, c in [
                    (0.06, 0.06, 0.4),
                    (7.8, 6.75, 0.4),
                    (8.35, 7, 0.0),
                    (8.35, 7, -0.52),
                    (0.06, 0.06, -0.52),
                ]
            ],
            steel,
            True,
        )
    profiles[i] = [(5.9, r - 8), (10.5, r - 1), (h - 15, r - 1), (h - 10, neck - 1), (h - 6.4, neck - 1.7)]
    finish()


def cup(i):
    start(i)
    lathe(
        "label",
        [
            (3, 0.05),
            (3, 19),
            (0, 22),
            (0, 24),
            (6, 25),
            (14, 26.1),
            (48, 30.75),
            (98, 37.55),
            (111, 39.1),
            (116, 39.8),
            (117, 41.5),
            (119, 42.45),
            (120.4, 42.31),
            (121.4, 41.4),
            (121.6, 39.7),
        ],
        lambda j, k: (k / 128, [0, 0, 0, 0, 0.035, 0.115, 0.4, 0.81, 0.923, 0.966, 0.97, 0.985, 0.99, 1, 1][j]),
    )
    profiles[i] = [(8.0, 20.7), (21.0, 24.35), (92.0, 32.9), (109.0, 34.4), (114.0, 29.0)]
    finish()


def bottle(i, body, lip, paint=None):
    start(i)
    # Every bottle has a hollow rolled mouth and a return wall down the neck.
    h, r = lip
    foot = body[0][1]
    neck = body[-1][1]
    outline = (
        [(4, 0.06), (4, foot - 8), (1, foot - 4), (0, foot - 2), (0, foot - 0.9)]
        + body
        + [
            (h - 7, r - 1.8),
            (h - 6, r - 0.35),
            (h - 5.2, r),
            (h - 1.4, r),
            (h - 0.35, r - 0.32),
            (h, r - 1),
            (h, r - 2),
            (h - 0.6, neck - 1.7),
            (h - 2, neck - 1.95),
        ]
    )
    inner = [(z, r - 1.85) for z, r in body if z >= 7]
    lathe("glass", outline + inner[::-1] + [(6.0, foot - 2.1), (6.0, 0.06)], steel)
    profiles[i] = [(7.4, foot - 2.8)] + [(z, r - 2.55) for z, r in body if z > 7.4] + [(h - 4, neck - 2.55)]
    if paint:
        z, t, rad = paint
        band("label", z, t, rad + 0.31)
    if i == 63:
        pts = []
        for j in range(320):
            z = 140 + 153 * j / 319
            a = 3.81 * tau * j / 319
            r = np.interp(z, *zip(*body)) + 0.52
            pts.append([r * cos(a), r * sin(a), z])
        rope("coil", pts, 1.33, (1.5 / 32, 31.5 / 32))
    if i in (103, 104):
        lathe(
            "gold",
            [(h - 46, neck + 0.12), (h - 44, neck + 0.56), (h - 39, neck + 0.56), (h - 38, neck + 0.12)],
            gold,
        )
        lathe("trim", [(h - 16, neck + 0.2), (h - 14, neck + 0.5), (h - 13, neck + 0.2)], gold)
    finish()


def tumbler(i, r, h):
    start(i)
    if i == 215:
        outside = [
            (0.2, 22),
            (1.4, 24.5),
            (4, 28),
            (10, 33.5),
            (16, 37),
            (25, 40.15),
            (35, 42.25),
            (44, 43.25),
            (53, 43.32),
            (63, 42.92),
            (76, 41.82),
            (89, 40.19),
            (101, 38.1),
            (109, 36.32),
        ]
        floor = 6
        wall = 1.42
    else:
        outside = [
            (0.25, r * 0.87),
            (1.1, r * 0.918),
            (4, r * 0.947),
            (13, r * 0.959),
            (17, r * 0.966),
            (19, r * 0.952),
            (25, r * 0.94),
            (h * 0.68, r * 0.97),
            (h - 6, r * 0.997),
            (h - 1, r),
        ]
        floor = 17
        wall = 2.22
    rim = outside[-1][1]
    outer = (
        [(1, 0.08), (1, outside[0][1] - 3), (0, outside[0][1] - 0.8)]
        + outside
        + [(h - 0.21, rim - 0.26), (h, rim - 0.64)]
    )

    def facets(j, a):
        if i == 215 or j < 4 or j >= len(outer) - 3:
            return 0.0
        return (0.5 + 0.5 * cos(24 * a)) * (0.16 if j >= 9 else 0.72)

    lathe("glass", outer, steel, 192, facets)
    inner = (
        [(floor, 0.05), (floor, 27 if i == 215 else r * 0.81)]
        + [(z, rad - wall) for z, rad in outside if z > floor + 1]
        + [(h - 0.55, rim - wall), (h, rim - 0.64)]
    )
    lathe("inner", inner[::-1], steel, 192)
    profiles[i] = (
        [(floor + 1.0, 26 if i == 215 else r * 0.79)]
        + [(z, rad - wall - 0.66) for z, rad in outside if z > floor + 1.5 and z < h - 1.1]
        + [(h - 2.0, rim - wall - 1.0)]
    )
    finish()


for i in [72, 73, 74, 113, 119, 120, 121, 122, 123, 124, 158, 161, 162, 164, 165, 166, 167, 168, 169, 170, 171]:
    r, h = (
        (39.26, 195.6)
        if i in (72, 74, 167, 168, 169)
        else (39.26, 170.2)
        if i == 73
        else (37.23, 186.9)
        if i in (119, 120)
        else (37.58, 139.7)
        if i in (121, 122, 123)
        else (37.04, 139.6)
        if i in (161, 162, 170, 171)
        else (38.69, 139.6)
    )
    can(i, r, h)
for i in (112, 114, 117):
    cup(i)
bottle(
    63,
    [
        (1, 39),
        (5, 41.8),
        (8, 42.28),
        (161, 42.28),
        (173, 41.4),
        (188, 37.8),
        (201, 32.45),
        (218, 25.7),
        (234, 19.75),
        (249, 16.2),
        (268, 13.81),
        (286, 13.44),
    ],
    (296.3, 16.8),
    (22, 139, 42.28),
)
bottle(
    67,
    [
        (1, 41),
        (5, 43.5),
        (8, 44.14),
        (158, 44.14),
        (175, 43.5),
        (186, 40.95),
        (194, 36.3),
        (210, 27.9),
        (224, 20.7),
        (243, 15.05),
        (256, 12.2),
        (291, 11.32),
    ],
    (302, 15.6),
    (18, 150, 44.14),
)
bottle(
    68,
    [
        (1, 41),
        (5, 43.1),
        (9, 43.73),
        (154, 43.73),
        (170, 42.82),
        (187, 38.1),
        (201, 30.5),
        (212, 22.5),
        (223, 16.9),
        (238, 13.2),
        (257, 12.75),
        (290, 12.1),
    ],
    (300.7, 15.8),
    (26, 151, 43.73),
)
start(69)
band("label", 13.2, 134.45, 32.7)
finish()
for i, r, h in [(103, 35.17, 246.4), (104, 43.5, 306.95)]:
    bottle(
        i,
        [
            (1, r - 2.5),
            (4, r - 0.77),
            (8, r),
            (h * 0.56, r),
            (h * 0.6, r - 0.72),
            (h * 0.66, r * 0.89),
            (h * 0.75, r * 0.66),
            (h * 0.83, 12.7),
            (h - 50, 11.95),
            (h - 9, 11.95),
        ]
        if i == 104
        else [
            (1, r - 2.5),
            (4, r - 0.77),
            (8, r),
            (135, r),
            (146, 33.9),
            (164, 28.85),
            (187, 19.5),
            (195, 12.1),
            (237, 11.95),
        ],
        (h, 14.52),
        (17, h * 0.55, r),
    )
for i in (105, 106):
    bottle(
        i,
        [
            (1, 43.2),
            (6, 46.9),
            (11, 47.45),
            (34, 47.45),
            (40, 46),
            (51, 44.02),
            (193, 44.02),
            (199, 42.7),
            (205, 39.36),
            (223, 28.6),
            (239, 19.9),
            (251, 14.65),
            (270, 13.5),
            (298, 13.1),
        ],
        (308.3, 15.5),
    )
bottle(
    107,
    [
        (1, 33),
        (4, 34.7),
        (8, 35.19),
        (151, 35.19),
        (159, 34.78),
        (170, 32.6),
        (184, 27.4),
        (199, 18.14),
        (212, 14.2),
        (221, 12.26),
        (236, 11.71),
    ],
    (246.45, 14.52),
    (67, 146, 35.19),
)
bottle(
    207,
    [
        (1, 42),
        (7, 45.46),
        (16, 46.9),
        (23, 45),
        (28, 43.59),
        (150, 43.59),
        (157, 45.4),
        (166, 47.23),
        (178, 46.12),
        (191, 40.2),
        (204, 29.31),
        (215, 21.4),
        (238, 17.51),
        (260, 14.85),
        (295, 13.1),
    ],
    (305.8, 15.5),
    (30, 149, 43.59),
)
bottle(
    216,
    [
        (1, 41),
        (5, 43.2),
        (8, 44.02),
        (160, 44.02),
        (175, 43.6),
        (190, 39.2),
        (201, 32.7),
        (216, 22.7),
        (228, 15.1),
        (235, 13.1),
        (298, 12.8),
    ],
    (308.4, 15.5),
)
for arg in [(208, 39.56, 102.1), (214, 47.84, 100), (215, 43.36, 110)]:
    tumbler(*arg)
(dest / "profiles.json").write_text(json.dumps(profiles))
(dest / "parts.json").write_text(json.dumps(spec))
bpy.ops.wm.save_as_mainfile(filepath=str(dest / "VR-Beverages.blend"), compress=True)
