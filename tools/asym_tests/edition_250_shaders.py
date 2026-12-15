"""Rebuild the 95 compatible shader overrides using an unmodified 0.2.8.5 shader folder.

The generated files are already in edition/core. Requires the SDK DXC and
tools/single_pass_tests/dxil_tool.cpp built at build/single-pass-tests/Release.
Adapted from the official 0.3.0 shader generators (c046606).
"""
from pathlib import Path
import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/hidden_area_tests'))
import ham_shaders as ham
import dxil_container as dc


def normalize_histogram_total(ir):
    """Replace the engine's hardcoded 65532.0 total-pixel assumption in m_histogramAverage with the actual sum
    of localHistogram[0..512]. Under VR hidden-area masking, close depth masking (>= 0.9) and sky masks,
    masked pixels drop out of the histogram so `lowPercentile * 65532` can exceed the actual populated weight,
    consuming every bin and collapsing L to -8.0 (minLum -> progressive whiteout)."""
    m_glob = re.search(r'getelementptr \[512 x i32\], \[512 x i32\] addrspace\(3\)\* (@[^\s,]+), i32 0, i32 %\d+', ir)
    if not m_glob:
        raise ValueError('localHistogram[512] global not found')
    hist_sym = m_glob.group(1)

    m_cuts = list(re.finditer(r'(?m)^  (%\d+) = fmul fast float (%\d+), 6\.553200e\+04$', ir))
    if len(m_cuts) != 2:
        raise ValueError('expected 2 percentile * 65532.0 multiplications, found %d' % len(m_cuts))
    blk_matches = list(re.finditer(r'(?m)^; <label>:(\d+)[^\n]*\n', ir[:m_cuts[0].start()]))
    if not blk_matches:
        raise ValueError('histogram setup block label not found')
    setup_blk = blk_matches[-1]
    setup_label = '%' + setup_blk.group(1)

    loop_hdr = re.search(r'(?m)^; <label>:(\d+)[^\n]*\n', ir[m_cuts[1].end():])
    if not loop_hdr:
        raise ValueError('histogram integration loop label not found')
    loop_start = m_cuts[1].end() + loop_hdr.end()

    sum_block = '\n'.join([
        '  br label %asym.ht.loop',
        '',
        'asym.ht.loop:                                     ; preds = %asym.ht.loop, ' + setup_label,
        '  %asym.ht.sum = phi float [ 0.000000e+00, ' + setup_label + ' ], [ %asym.ht.next, %asym.ht.loop ]',
        '  %asym.ht.i = phi i32 [ 0, ' + setup_label + ' ], [ %asym.ht.inc, %asym.ht.loop ]',
        '  %asym.ht.p = getelementptr [512 x i32], [512 x i32] addrspace(3)* ' + hist_sym + ', i32 0, i32 %asym.ht.i',
        '  %asym.ht.v = load i32, i32 addrspace(3)* %asym.ht.p, align 4',
        '  %asym.ht.f = uitofp i32 %asym.ht.v to float',
        '  %asym.ht.w = fmul fast float %asym.ht.f, 0x3EF0000000000000',
        '  %asym.ht.next = fadd fast float %asym.ht.sum, %asym.ht.w',
        '  %asym.ht.inc = add nuw nsw i32 %asym.ht.i, 1',
        '  %asym.ht.end = icmp eq i32 %asym.ht.inc, 512',
        '  br i1 %asym.ht.end, label %asym.ht.done, label %asym.ht.loop',
        '',
        'asym.ht.done:                                     ; preds = %asym.ht.loop',
        '  %asym.ht.tot = call float @dx.op.binary.f32(i32 35, float %asym.ht.next, float 1.000000e+00)',
    ]) + '\n'

    # Rewrite the loop entry PHIs coming from setup_label so they come from %asym.ht.done, and swap 65532.0 -> %asym.ht.tot.
    before = ir[:setup_blk.end()]
    middle = ir[setup_blk.end():loop_start]
    after = ir[loop_start:]

    middle, n_sub = re.subn(r'(?m)^(  %\d+ = fmul fast float %\d+, )6\.553200e\+04$', r'\1%asym.ht.tot', middle)
    if n_sub != 2:
        raise ValueError('expected 2 percentile substitutions, did %d' % n_sub)

    after_lines = after.split('\n')
    phi_rewrites = 0
    for idx, line in enumerate(after_lines):
        if ' = phi ' in line:
            new_line = re.sub(r'(, )' + re.escape(setup_label) + r'( \])', r'\1%asym.ht.done\2', line)
            if new_line != line:
                after_lines[idx] = new_line
                phi_rewrites += 1
        elif line.strip():
            break
    if phi_rewrites < 2:
        raise ValueError('expected histogram loop PHIs from %s, rewrote %d' % (setup_label, phi_rewrites))

    return before + sum_block + middle + '\n'.join(after_lines)


def guard_dpl_culled(ir):
    """Belt-and-suspenders guard for DPL-lit particle vertex shaders: if DPL is active (b4[0].x < 1.0)
    and SDPLParticleData.lod (t77 offset 0) >= 6 (culled / no DPL tile allocated), push SV_Position
    outside clip space so the quad cannot decode lod=6 as a 128x128 multi-tile atlas region."""
    if '%"class.StructuredBuffer<SDPLParticleData>"' not in ir:
        return ir
    m_t77 = re.search(
        r'(?m)^  (%\d+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 0, i32 \d+, i32 77, i1 false\)',
        ir,
    )
    m_b4 = re.search(
        r'(?m)^  (%\d+) = call %dx\.types\.Handle @dx\.op\.createHandle\(i32 57, i8 2, i32 \d+, i32 4, i1 false\)',
        ir,
    )
    if not m_t77 or not m_b4:
        return ir
    t77, b4 = m_t77.group(1), m_b4.group(1)
    m_lod_ld = re.search(
        r'(?m)^  (%\d+) = call %dx\.types\.ResRet\.i32 @dx\.op\.bufferLoad\.i32\(i32 68, %dx\.types\.Handle '
        + re.escape(t77) + r', i32 %\d+, i32 0\)',
        ir,
    )
    if not m_lod_ld:
        return ir
    m_lod = re.search(
        r'(?m)^  (%\d+) = extractvalue %dx\.types\.ResRet\.i32 ' + re.escape(m_lod_ld.group(1)) + r', 0\b',
        ir,
    )
    m_b4_ld = re.search(
        r'(?m)^  (%\d+) = call %dx\.types\.CBufRet\.f32 @dx\.op\.cbufferLoadLegacy\.f32\(i32 59, %dx\.types\.Handle '
        + re.escape(b4) + r', i32 0\)',
        ir,
    )
    if not m_lod or not m_b4_ld:
        return ir
    m_b4_x = re.search(
        r'(?m)^  (%\d+) = extractvalue %dx\.types\.CBufRet\.f32 ' + re.escape(m_b4_ld.group(1)) + r', 0\b',
        ir,
    )
    if not m_b4_x:
        return ir
    m_dpl_on = re.search(
        r'(?m)^  (%\d+) = fcmp fast olt float ' + re.escape(m_b4_x.group(1)) + r', 1\.000000e\+00\b',
        ir,
    )
    if not m_dpl_on:
        return ir
    stores = list(re.finditer(
        r'(?m)^  call void @dx\.op\.storeOutput\.f32\(i32 5, i32 0, i32 0, i8 ([0-3]), float ([^)]+)\).*$',
        ir,
    ))
    if len(stores) != 4 or [int(s.group(1)) for s in stores] != [0, 1, 2, 3]:
        raise RuntimeError('Unexpected SV_Position stores in SDPL particle VS')
    if max(m_lod.end(), m_dpl_on.end()) > stores[0].start():
        raise RuntimeError('SDPL lod / enable computed after SV_Position store')
    lod, dpl_on = m_lod.group(1), m_dpl_on.group(1)
    vals = [s.group(2) for s in stores]
    guard = (
        f'  %pf.dpl.cull = icmp uge i32 {lod}, 6\n'
        f'  %pf.dpl.drop = and i1 {dpl_on}, %pf.dpl.cull\n'
        f'  %pf.dpl.p0 = select i1 %pf.dpl.drop, float 2.000000e+00, float {vals[0]}\n'
        f'  %pf.dpl.p1 = select i1 %pf.dpl.drop, float 2.000000e+00, float {vals[1]}\n'
        f'  %pf.dpl.p2 = select i1 %pf.dpl.drop, float 2.000000e+00, float {vals[2]}\n'
        f'  %pf.dpl.p3 = select i1 %pf.dpl.drop, float 1.000000e+00, float {vals[3]}\n'
    )
    new_stores = ''.join(
        f'  call void @dx.op.storeOutput.f32(i32 5, i32 0, i32 0, i8 {c}, float %pf.dpl.p{c})\n'
        for c in range(4)
    )
    return ir[:stores[0].start()] + guard + new_stores + ir[stores[3].end() + 1:]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stock", type=Path, help="Original port's cyberpunkvrport/shaders")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    entries = json.loads(Path(__file__).with_suffix(".json").read_text())
    args.output.mkdir(parents=True, exist_ok=False)
    for name, digest in entries.items():
        original = args.stock / name
        data = original.read_bytes()
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f"Expected stock port 0.2.8.5 input for {name}")
        path = args.output / name
        path.parent.mkdir(exist_ok=True)
        if name == "asym_expo/1a6a7c32da1959d6.dxil":
            # Upstream's input is byte-identical in 2.50 and 2.51. Reuse its signed result.
            path.write_bytes((ROOT / "src/Shaders" / name).read_bytes())
        elif path.parent.name in ("asym_expo", "asym_particles"):
            transform = normalize_histogram_total if path.parent.name == "asym_expo" else guard_dpl_culled
            with tempfile.TemporaryDirectory() as w:
                ir = ham.disassemble(data, Path(w))
                patched = transform(ir)
                if patched == ir:
                    raise ValueError(f"Unrecognized {name}")
                path.write_bytes(ham.assemble(patched, Path(w)))
        else:
            group = {"asym": "fog", "stereo_light_merge": "light_buffers", "asym_ao": "ao"}[path.parent.name]
            tool = Path(__file__).with_name(f"foveated_{group}_shader.py")
            subprocess.run([sys.executable, "-B", tool, "--in", original, "--out", path], check=True)
        patched = path.read_bytes()
        if dc.dxil_hash(patched) != patched[4:20]:
            raise ValueError(f"Invalid DXIL hash for {name}")
    print(f"Validated {len(entries)} game 2.50 shader overrides")


if __name__ == '__main__':
    main()
