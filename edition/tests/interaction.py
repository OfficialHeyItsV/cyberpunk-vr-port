"""Compile the frame selection, hit depth, wheel and timing logic without a headset."""
from pathlib import Path
import re
import subprocess
import tempfile

crates = Path(__file__).resolve().parents[2] / "rust/crates"
mech = crates / "cvr-ffi/src/mechanics"
rig = crates / "cvr-rig/src/vrik"


def load(path):
    return path.read_text(encoding="utf-8-sig")


def section(src, start, end):
    begin = src.index(start)
    return src[begin:src.index(end, begin + 1)]


def function(src, name):
    return section(src, "fn " + name + "(", "\n}") + "\n}\n"


wheel = load(mech / "menu_wheel.rs")
host = load(crates / "cvr-host/src/consume.rs")
camera = load(rig / "camera_link.rs")
overlay = load(crates / "cvr-render/src/overlay_crosshair.rs")
projection = load(crates / "cvr-camera/src/overlay_projection.rs")
frames = section(camera, "#[repr(C)]\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct LaserSample", "/// DOT-01: keep")
frames = re.sub(r"^static LASER_FRAMES:.*$", "", frames, flags=re.M)
constants = "\n".join(re.findall(r"^const (?:CW|CH|CX|CY|HOVER|THROUGH|POINT_MOST):.*$", wheel, re.M))
radii = "\n".join(re.findall(r"^pub const R_SUB(?:_MOST)?:.*$", host, re.M))
assert "SCENE_CAMERA" not in load(rig / "vr_menu.rs")
assert "LASER_AIMED" not in overlay and "aimed_sight" not in overlay
assert "g_isAiming" not in section(overlay, "fn cvr_overlay_barrel_crosshair()", "let mut beam_drawn")
code = (
    "#![allow(dead_code)]\n"
    + f'#[path="{(mech / "gesture_time.rs").as_posix()}"] mod gesture_time;\n'
    + "mod cvr_camera { pub mod overlay_projection { pub " + function(projection, "rotate") + "}}\n"
    + frames + function(overlay, "dot_distance")
    + "type V3 = [f64; 3];\nmod con {\n" + radii + "\n}\n" + constants + "\n"
    + section(wheel, "struct Point {", "fn point(c:") + function(wheel, "wheel_hit")
    + load(Path(__file__).with_suffix(".rs"))
)
with tempfile.TemporaryDirectory() as tmp:
    path = Path(tmp) / "interaction.rs"
    path.write_text(code, encoding="utf-8")
    binary = path.with_suffix(".exe")
    subprocess.run(["rustc", "--edition=2021", "--test", str(path), "-o", str(binary)], check=True)
    subprocess.run([binary], check=True)
