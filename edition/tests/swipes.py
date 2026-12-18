"""Run the port's sword sweep with deterministic contacts in place of the game API."""

import json
import os
import re
from pathlib import Path
import subprocess
import tempfile

crates = Path(__file__).resolve().parents[2] / "rust/crates"
mech = crates / "cvr-ffi/src/mechanics"
blade = mech / "blade"
source = (blade / "mod.rs").read_text(encoding="utf-8")
model = json.loads((mech / "hand_collision/weapon_shapes.json").read_text())
tip = max(model["w_katana__common"], key=lambda row: row[5])
assert abs(tip[5] - 0.9177) < 0.0001 and abs((tip[2] + tip[3]) / 2 + 0.0551) < 0.0001


def part(start, end):
    i = source.index(start)
    return source[i : source.index(end, i)]


def function(name):
    return part("pub(super) fn " + name + "(", "\n}") + "\n}\n"


code = Path(__file__).with_suffix(".rs").read_text(encoding="utf-8")
code = code.replace("/*GEOMETRY*/", (crates / "cvr-physhands/src/blade_contact.rs").as_posix())
code = code.replace("/*SWIPE*/", (blade / "swipe.rs").as_posix())
code = code.replace(
    "/*PRODUCTION*/",
    "\n".join(
        [
            part("pub(super) type Sh", "pub(super) fn p4"),
            part("#[derive(Default)]\npub(super) struct Entry", "/// VrBladeSlotAttachment"),
            function("closest"),
            function("swept_trace"),
            function("can_claim_entry"),
            function("sweep"),
        ]
    ),
)
wc = (mech / "weapon_combat.rs").read_text()
settings = (crates / "cvr-settings/src/melee_force.rs").read_text()
control = Path(__file__).with_name("tracking.rs").read_text()


def piece(a, b):
    start = wc.index(a)
    return wc[start : wc.index(b, start)]


tracking = (
    piece("const SWING_SPEED:", "const JUMP_MUTE:")
    + piece("const JUMP_MUTE:", "\n")
    + piece("fn v3(", "type R<T>")
    + piece("#[derive(Clone)]\nstruct OSample", "struct Ordinary {")
    + piece("struct Ordinary {", "\n}")
    + "\n}\n"
    + piece("fn controller_travel(", "\n    Ok(tracking)\n}")
    + "\n    Ok(tracking)\n}"
)


def rust_function(source, name):
    start = source.index("pub fn " + name + "(")
    return source[start : source.index("\n}", start)] + "\n}\n"


control = control.replace("/*INPUT*/", tracking).replace(
    "/*SETTINGS*/", rust_function(settings, "short_stroke_speed")
)
code = code.replace(
    "mod mechanics {",
    """mod blade_natives {
    pub fn tracking_basis() -> [f32; 4] { [1.,0.,0.,1.] }
}
mod mechanics {"""
    + f'#[path = "{(mech / "hammer.rs").resolve().as_posix()}"] mod hammer;\n'
    + control,
)
code = code.replace("mod swipe;", "pub(super) mod swipe;")
for name in ("npc", "sword", "katana", "reset"):
    code = code.replace("fn " + name + "(", "pub(super) fn " + name + "(")
code = code.replace(
    "    mod gesture_time {",
    """    mod gesture_time {
        pub fn rearmed(_: f64, _: bool) -> bool { true }""",
)
flinch = (mech / "melee_flinch.rs").read_text()
force = (mech / "melee_force.rs").read_text()
math = "\n".join(re.findall(r"pub const (?:TWO_HANDS|STAGGER_DEFAULT|FULL_SPEED_DEFAULT|DAMAGE_CAP|DAMAGE_FLOOR|FLINCH_(?:MAX|SECS|PEAK)):[^;]+;", settings))
math += "".join(rust_function(settings, k) for k in ("force", "damage_factor", "swing_factor", "weight", "kill_impulse", "flinch_reach", "flinch_curve", "linear_melee", "linear_recoil", "recoil_curve"))
rig = Path(__file__).with_name("reactions.rs").read_text()
flinch = flinch[flinch.index("type V3 = ") :]
flinch = re.sub(r"    cvr_rig::[^\n]+", "    super::fake_rig::strike(side, part, target)", flinch)
rig = rig.replace("/*FORCE_MATH*/", math).replace("/*FLINCH*/", flinch)
code = code[: code.index("    mod belt {")] + rig + "\n" + code[code.index("    mod blade {") :]
fake = """
        use super::force_settings as mf;
        type V3 = [f64; 3];
        fn b(_: &Handle, field: &str) -> bool {
            match field {
                "IsAttached" | "IsActive" => true,
                "IsRagdolling" => super::fake_rig::GOING_DOWN.get(),
                _ => false
            }
        }
        struct Seen { weapon:&'static str, weight:f64, two:bool, side:i32, point:V3, motion:V3 }
        impl Seen { fn force(&self)->f64 { 5.0 } }
        fn seen(_: &Handle, _: u64)->Option<Seen> {
            Some(Seen {weapon:"Wea_Katana",weight:1.,two:false,side:1,point:[0.;3],motion:[0.;3]})
        }
"""
fake += force[force.index("fn sub(a: V3,") : force.index("fn now() -> f64")]
fake += force[force.index("pub(super) fn can_flinch(") :]
code = code.replace("    mod melee_force {", "    mod melee_force {" + fake, 1)
code = code.replace("    mod blade {", "    mod blade { pub(super) fn kind(w: &Handle)->i32{if hammer(w){-1}else{2}}", 1)
code = code.replace("            instance: *mut u8,", "            pub(super) instance: *mut u8,")
code = code.replace("fn is_null(&self)", "pub(super) fn is_null(&self)")
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp) / "replay.rs"
    src.write_text(code, encoding="utf-8")
    exe = src.with_suffix(".exe" if os.name == "nt" else "")
    subprocess.run(["rustc", "--edition=2021", "--test", str(src), "-o", str(exe)], check=True)
    subprocess.run([exe], check=True)
