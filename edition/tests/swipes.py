"""Run the port's sword sweep with deterministic contacts in place of the game API."""
import json
import os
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
    return source[i:source.index(end, i)]


def function(name):
    return part("pub(super) fn " + name + "(", "\n}") + "\n}\n"


code = Path(__file__).with_suffix(".rs").read_text(encoding="utf-8")
code = code.replace("/*GEOMETRY*/", (crates / "cvr-physhands/src/blade_contact.rs").as_posix())
code = code.replace("/*SWIPE*/", (blade / "swipe.rs").as_posix())
code = code.replace("/*PRODUCTION*/", "\n".join([
    part("pub(super) type Sh", "pub(super) fn p4"),
    part("#[derive(Default)]\npub(super) struct Entry", "/// VrBladeSlotAttachment"),
    function("swept_trace"), function("can_claim_entry"), function("sweep")
]))
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp) / "replay.rs"
    src.write_text(code, encoding="utf-8")
    exe = src.with_suffix(".exe" if os.name == "nt" else "")
    subprocess.run(["rustc", "--edition=2021", "--test", str(src), "-o", str(exe)], check=True)
    subprocess.run([exe], check=True)
