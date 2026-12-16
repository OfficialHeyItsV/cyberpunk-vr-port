"""Clip the new cavity to each supported direction while preserving the volume of each sip."""

from pathlib import Path
import numpy as np, manifold3d as md
from scipy.optimize import brentq
from vol import calc
from surface import unit
import sys, json, math

D = Path(sys.argv[1])
repo = Path.cwd()
loads = lambda p: json.loads(p.read_bytes())
import ast

directions = np.array(
    ast.literal_eval(
        (repo / "rust/crates/cvr-ffi/src/mechanics/consume_pours.rs")
        .read_text()
        .split("50] = ", 1)[1]
        .split(";", 1)[0]
        .replace(",\n]", "]")
    )
)
assert directions.shape == (50, 3)
fl = loads(repo / "edition/fluids.json")
profiles = loads(D / "profiles.json")
folder = D / "volumes"
folder.mkdir(exist_ok=True)


def volume(i):
    profile = np.array(profiles[i])
    z, r = profile.T
    assert (np.diff(z) > 0).all(), (i, z)
    N = 48 if int(i) in [208, 214, 215] else 32
    a = np.arange(N) * math.tau / N
    P = np.stack(np.broadcast_arrays(np.cos(a) * r[:, None], np.sin(a) * r[:, None], z[:, None]), 2).reshape(-1, 3)
    count = len(P)
    P = np.vstack([P, [0, 0, z[0]], [0, 0, z[-1]]])
    j = np.arange(N)
    k = (j + 1) % N
    l = np.arange(count - N)
    h = l + 1 - N * ((l + 1) % N == 0)
    T = np.vstack(
        [
            np.stack(ix, 1)
            for ix in (
                (l, h, h + N),
                (l, h + N, l + N),
                (j * 0 + count, k, j),
                (j * 0 + count + 1, j + count - N, k + count - N),
            )
        ]
    )
    body = md.Manifold(md.Mesh64(P, T.astype("uint64")))
    assert body.status() == md.Error.NoError
    total = body.volume()
    solve = calc(P, T)
    res = {}
    for n, axis in enumerate(directions):
        f, lo, hi = solve(axis)
        for stage, target in enumerate(fl[i]["volumes"]):
            if i in ("112", "114", "117"):
                target = fl[i]["volumes"][0]
            d = brentq(lambda x: f(x) - target * total, lo, hi, xtol=0.00002)
            clipped = body.trim_by_plane(tuple(-axis), -d)
            assert clipped.status() == md.Error.NoError and abs(clipped.volume() / total - target) < 0.0001, (
                i,
                stage,
                n,
            )
            mesh = clipped.to_mesh64()
            u = mesh.vert_properties
            t = mesh.tri_verts.astype("i")
            cap = (abs(u @ axis - d) < 1.0e-6)[t].all(1)
            assert cap.any()
            side = t[~cap]
            x, y, w = u[side].transpose(1, 0, 2)
            Nrm = unit(np.cross(y - x, w - x))
            normals = np.zeros_like(u)
            for ix in side.T:
                np.add.at(normals, ix, Nrm)
            ids, remap = np.unique(t[cap].ravel(), return_inverse=True)
            key = f"{stage}_{n}"
            res[key + "p"] = np.vstack([u, u[ids]]).astype("f")
            res[key + "t"] = np.vstack([side, remap.reshape(-1, 3) + len(u)]).astype("i")
            res[key + "n"] = np.vstack([unit(normals), np.tile(axis, (len(ids), 1))]).astype("f")
    np.savez(folder / (i + ".npz"), **res, total=total)


if __name__ == "__main__":
    for i in sys.argv[2:] or profiles:
        volume(i)
        print(i, flush=True)
