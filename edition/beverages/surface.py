"""Two-sided RED4 mesh tools. Keep material slots, appearance masks and LOD order stable."""

import base64, copy, hashlib
import numpy as np


def root(doc):
    o = doc["Data"]["RootChunk"]
    b = o["renderResourceBlob"]["Data"]
    return o, b, b["header"], base64.b64decode(b["renderBuffer"]["Bytes"])


def unpack(c, buf, h):
    layout = c["chunkVertices"]["vertexLayout"]
    stride = layout["slotStrides"]["Elements"]
    assert list(stride[:4]) == [8, 4, 8, 8] and not any(stride[4:7])
    offsets = c["chunkVertices"]["byteOffsets"]["Elements"]
    start = h["indexBufferOffset"] + c["chunkIndices"]["teOffset"]
    return [buf[o : o + c["numVertices"] * s] for o, s in zip(offsets[:4], stride[:4])], np.frombuffer(
        buf, "<u2", count=c["numIndices"], offset=start
    ).reshape(-1, 3)


def finish(name, doc, parts):
    o, b, h, _ = root(doc)
    vb = bytearray()
    ib = bytearray()
    chunks = []
    for template, (streams, t) in parts:
        c = copy.deepcopy(template)
        offsets = c["chunkVertices"]["byteOffsets"]["Elements"]
        nv = len(streams[0]) // 8
        assert 0 < nv < 65536 and t.max() < nv and t.min() >= 0
        for j, (data, stride) in enumerate(zip(streams, (8, 4, 8, 8))):
            assert len(data) == nv * stride
            vb.extend(bytes(-len(vb) % 16))
            offsets[j] = len(vb)
            vb.extend(data)
        ib.extend(bytes(-len(ib) % 4))
        c["chunkIndices"]["teOffset"] = len(ib)
        ib.extend(t.astype("<u2").tobytes())
        c["numVertices"] = nv
        c["numIndices"] = t.size
        chunks.append(c)
    assert len(chunks) <= 64
    h["renderChunkInfos"] = chunks
    h["vertexBufferSize"] = len(vb)
    vb.extend(bytes(-len(vb) % 1024))
    h["indexBufferOffset"] = len(vb)
    h["indexBufferSize"] = len(ib)
    vb.extend(ib)
    b["renderBuffer"]["Bytes"] = base64.b64encode(vb).decode()
    o["geometryHash"] = str(int.from_bytes(hashlib.sha256(vb + name.encode()).digest()[:8], "little"))


def unit(x):
    return x / np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1.0e-12)


def snorm(x, w):
    y = np.rint(np.clip(x * 0.5 + 0.5, 0, 1) * 1023).astype("<u4")
    return y[:, 0] | (y[:, 1] << 10) | (y[:, 2] << 20) | np.uint32(w << 30)


def new_mesh(h, points, tri, uv, normals=None):
    sc, off = [np.array([h[k][t] for t in "XYZ"]) for k in ("quantizationScale", "quantizationOffset")]
    p = np.rint((points - off) / sc * 32767)
    assert np.max(np.abs(p)) <= 32767, (p.min(0), p.max(0), sc, off)
    if normals is None:
        a, b, c = points[tri].transpose(1, 0, 2)
        normals = np.zeros_like(points)
        cross = np.cross(c - a, b - a)
        for ix in tri.T:
            np.add.at(normals, ix, cross)
    n = unit(normals)
    tang = unit(np.cross(n, np.eye(3)[np.argmin(abs(n), axis=1)]))
    verts = np.column_stack((p, np.full(len(p), 32767))).astype("<i2")
    normal = np.column_stack((snorm(n, 0), snorm(tang, 3))).astype("<u4")
    return [
        verts.tobytes(),
        np.array(uv, "<f2").tobytes(),
        normal.tobytes(),
        bytes.fromhex("ffffffff00000000") * len(p),
    ], tri
