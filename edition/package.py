"""Create separate MO2 archives in a new directory. Only reads the game and mods."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile
from world_items import make_world
from held_surfaces import make_hands
ROOT = Path(__file__).resolve().parent
DLL = "cyberpunkvrport/cyberpunkvrport.dll"
CELLAR = "archive/pc/mod/vr_cellar_r123.archive"


def sha(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest().upper()


def require(p, expected):
    if not p.is_file() or sha(p) != expected:
        raise SystemExit(f"Missing or wrong version of {p}")


def read(name):
    return json.loads((ROOT / name).read_bytes())


def wk(*args):
    p = subprocess.run([str(a) for a in args], capture_output=True)
    if p.returncode or b": Error" in p.stdout:
        raise SystemExit((p.stdout + p.stderr)[-1200:].decode(errors="replace"))


def make_audio(tool, game, tmp, core):
    table = read("audio.json")
    audio = tmp / "audio"
    audio.mkdir()
    ids = sorted(set(value[0] for value in table.values()))
    wk(tool, "uncook", game / "archive/pc/content/audio_2_soundbanks.archive",
       "-gp", game, "-r", r"sfx_container\.opusinfo$", "--opus-hashes", ",".join(ids), "-o", audio)
    waves = {p.stem: p for p in audio.rglob("*.wav")}
    dst = core / "cyberpunkvrport/lua/CyberpunkVRPort_MeleeSounds/game"
    dst.mkdir(parents=True)
    for name, (code, digest) in table.items():
        wav = waves.get(code, audio / (code + ".wav"))
        require(wav, digest)
        shutil.copyfile(wav, dst / name)


def write_zip(folder, target):
    with zipfile.ZipFile(target, "x", zipfile.ZIP_DEFLATED, compresslevel=3) as z:
        for p in sorted(folder.rglob("*")):
            if p.is_file():
                z.write(p, p.relative_to(folder).as_posix())
    with zipfile.ZipFile(target) as z:
        bad = z.testzip()
        if bad:
            raise SystemExit(f"ZIP verification failed at {bad}")
    print(sha(target), target.name, flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--game", required=True, type=Path)
    p.add_argument("--wk", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path, help="New output directory")
    p.add_argument("--mods", type=Path, help="Read-only MO2 mods directory")
    p.add_argument("--addon", action="append", default=[], help="Optional patch name from addons.json, or all")
    p.add_argument("--dll", type=Path, help="Use a locally built DLL in place of the included build")
    args = p.parse_args()
    game = args.game.resolve()
    tool = args.wk.resolve(strict=True)
    exe = game / "bin/x64/Cyberpunk2077.exe"
    version = subprocess.check_output(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
        "(Get-Item -LiteralPath $env:CVR_GAME_EXE).VersionInfo.ProductVersion"],
        env=dict(__import__("os").environ, CVR_GAME_EXE=str(exe)), text=True).strip()
    if version not in ("2.5", "2.50"):
        raise SystemExit(f"Expected game 2.50, found {version}")
    if args.mods:
        base = args.mods.resolve() / "CyberpunkVRPort-0.2.8.5"
        for rel, digest in read("stock.json").items():
            require(base / rel, digest)
    for rel, digest in read("runtime.json").items():
        require(ROOT / rel, digest)
    model = ROOT / "models/vr_cellar_r123"
    files = model / "betapatch/vr_cellar"
    entries = read("resources.json")
    if {f.relative_to(files).as_posix() for f in model.rglob("*") if f.is_file() and f.is_relative_to(files)} != set(entries) or sum(f.is_file() for f in model.rglob("*")) != len(entries):
        raise SystemExit("The model tree differs from resources.json")
    for name, digest in entries.items():
        require(files / name, digest)
    options = read("addons.json")
    chosen = list(options) if "all" in args.addon else list(dict.fromkeys(args.addon))
    for name in chosen:
        if name not in options:
            raise SystemExit(f"Unknown patch {name}")
        for spec in options[name]["patches"]:
            if not args.mods:
                raise SystemExit("Pass --mods to read the original dependencies")
            require(args.mods / spec["source"] / spec["path"], spec["before"])
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(prefix="cvr-") as d:
        tmp = Path(d)
        core = tmp / "core"
        shutil.copytree(ROOT / "core", core)
        if args.dll:
            shutil.copyfile(args.dll, core / DLL)
        wk(tool, "pack", model, "-o", (core / CELLAR).parent)
        if not (core / CELLAR).is_file():
            raise SystemExit("WolvenKit did not produce the item archive")
        print("Items", sha(core / CELLAR), flush=True)
        # Reopen the actual packed output. Both world and held props must
        # resolve the same closed set of VR materials without an extra mod.
        reopened = tmp / "reopened"
        reopened.mkdir()
        wk(tool, "unbundle", core / CELLAR, "-o", reopened)
        cooked = {str(f.relative_to(reopened)).replace(chr(92), "/"): sha(f)
                  for f in reopened.rglob("*") if f.is_file()}
        if cooked != {"betapatch/vr_cellar/" + k: v for k, v in entries.items()}:
            raise SystemExit("Packed item assets differ from resources.json")
        print("Verified", len(entries), "item assets", flush=True)
        make_world(tool, game, tmp, core, wk, require)
        make_hands(tool, game, tmp, core, wk)
        make_audio(tool, game, tmp, core)
        name = "CyberpunkVR-2.50-r144-MO2.zip"
        write_zip(core, out / name)
        for name in chosen:
            folder = tmp / name
            folder.mkdir()
            for rel in options[name]["files"]:
                dest = folder / rel
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / "optional" / name / rel, dest)
            for spec in options[name]["patches"]:
                rel = spec["path"]
                dst = folder / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(args.mods / spec["source"] / rel, dst)
                subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "-p2",
                    "--binary", "--whitespace=nowarn", str(ROOT / spec["diff"])], cwd=folder, check=True)
                require(dst, spec["after"])
            write_zip(folder, out / (name + ".zip"))


if __name__ == "__main__":
    main()
