"""Rebuild the stereo SSR overrides from the unmodified VR port 0.2.8.5.

Build the dxil_tool target in tools/single_pass_tests first. The assembler
and SDK match tools/hidden_area_tests/ham_shaders.py. The game needs only
the packaged DXIL. This generator never writes to the input directory.
"""

import argparse
import hashlib
from pathlib import Path
import sys
import tempfile


GROUP = "stereo_merge"
# Only these exact shader permutations are supported. Recheck the generated
# instructions when upgrading the base port or the Windows SDK.
INPUTS = {
    "056eafbcc8ee2a87.dxil": "c4fb31eebef2231d9a156d141f566ad146f690f17fb8b8ce1f06a8d700135998",
    "19fe7d5422b1206e.dxil": "4cd1991be49a57cec2ea121eae97786d0c593cd4931fe8ce11e73279bad68164",
    "2188c71b84b45ded.dxil": "66b5762b04e52fd21c2644e494cdb60302eaa7fe5b7345caa30ac991f4c996e3",
    "68de2bc2f8971207.dxil": "3377133bbf9d86ed902c15804ef2f6aad9413f4d070ea5806fd533fd8710c567",
    "6a766457f5744bdd.dxil": "124cb453e7dedffd7c2a3d7f5888980fdcbc55124f6aec60de99b2bb162512b3",
    "710492da1c504db5.dxil": "c6c5e5c64a2c4ffdaef2ff36e9b2bc0858973d752349f10fa41e9df2ae2017ba",
    "b39515454d8975e2.dxil": "eaaa5d446f7ba0c53175daf6cdda24a3e2dab37e7fe44b4204d563595b8c1351",
    "e3e6c1d2d6391955.dxil": "5c0013e372beed3dac743398e8a07e10bb17098ae84002a2ec6337d63da9a5e3",
}


def patch(ir):
    """Compress very bright reflected samples before blending with the probe."""
    # The game applies exposure after the merge. A single gain on
    # all three channels preserves hue. Values up to 0.5 pass through.
    # Missing hits (confidence zero) still use the original probe.
    last = "  %sm.b = phi float "
    if ir.count(last) != 1 or "%vr.peak" in ir:
        raise ValueError("Unrecognized SSR merge")
    pos = ir.index("\n", ir.index(last)) + 1
    if " phi " in ir[pos:].splitlines()[0]:
        raise ValueError("Incomplete merge block")
    prefix = ir[:pos]
    for channel in "rgb":
        definition = f"  %sm.{channel} = phi float "
        if prefix.count(definition) != 1:
            raise ValueError("Missing SSR color channel")
        prefix = prefix.replace(definition, f"  %vr.{channel} = phi float ")
    # DXIL binary opcode 35 is FMax. Above the knee, divide by
    # 1 + (peak - 0.5). This keeps the response continuous and monotone
    # while limiting how much one bright screen-space hit can contribute.
    return prefix + """  %vr.rg = call float @dx.op.binary.f32(i32 35, float %vr.r, float %vr.g)
  %vr.peak = call float @dx.op.binary.f32(i32 35, float %vr.rg, float %vr.b)
  %vr.delta = fadd fast float %vr.peak, -5.000000e-01
  %vr.over = call float @dx.op.binary.f32(i32 35, float %vr.delta, float 0.000000e+00)
  %vr.den = fadd fast float %vr.over, 1.000000e+00
  %vr.keep = fdiv fast float 1.000000e+00, %vr.den
  %sm.r = fmul fast float %vr.r, %vr.keep
  %sm.g = fmul fast float %vr.g, %vr.keep
  %sm.b = fmul fast float %vr.b, %vr.keep
""" + ir[pos:]


def rebuild(source, output, assembler=None):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools" / "hidden_area_tests"))
    import dxil_container
    import ham_shaders

    if assembler is not None:
        ham_shaders.DXIL_TOOL = assembler.resolve(strict=True)
    if output.exists():
        raise FileExistsError(f"Use a fresh output directory: {output}")

    built = {}
    with tempfile.TemporaryDirectory() as temp:
        for name, digest in INPUTS.items():
            binary = (source / GROUP / name).read_bytes()
            if hashlib.sha256(binary).hexdigest() != digest:
                raise ValueError(f"Expected the original 0.2.8.5 shader: {name}")
            ir = ham_shaders.disassemble(binary, Path(temp))
            patched = ham_shaders.assemble(patch(ir), Path(temp))
            if patched[4:20] != dxil_container.dxil_hash(patched):
                raise ValueError(f"Invalid signed container: {name}")
            built[name] = patched

    dest = output / GROUP
    dest.mkdir(parents=True)
    for name, data in built.items():
        with (dest / name).open("xb") as file:
            file.write(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shaders", type=Path, help="Base port cyberpunkvrport/shaders")
    parser.add_argument("output", type=Path, help="New directory for comparison")
    parser.add_argument("--assembler", type=Path, help="Path to a built dxil_tool.exe")
    args = parser.parse_args()
    rebuild(args.shaders, args.output, args.assembler)
