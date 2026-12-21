"""Create separate MO2 archives in a new directory. Only reads the game and mods."""
import argparse
import hashlib
import json
import os
import stat
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile
from build_privacy import check, check_bytes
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


def source_files(folder):
    """Reject redirects before descending. Path.is_junction needs Python 3.12."""
    pending = [folder]
    while pending:
        path = pending.pop()
        info = path.lstat()
        if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            raise SystemExit(f"Unexpected link in package input {path.name}")
        if stat.S_ISDIR(info.st_mode):
            pending.extend(path.iterdir())
        elif stat.S_ISREG(info.st_mode):
            yield path
        else:
            raise SystemExit(f"Unexpected file type in package input {path.name}")


def core_manifest(root, runtime):
    folder = root / "core"
    entries = {name[5:]: value for name, value in runtime.items() if name.startswith("core/")}
    actual = {p.relative_to(folder).as_posix() for p in source_files(folder)}
    if actual != set(entries) or len({key.casefold() for key in actual}) != len(actual):
        raise SystemExit("The core tree differs from runtime.json")
    return entries


def write_zip(folder, target):
    if target.exists():
        raise FileExistsError(target)
    with tempfile.TemporaryDirectory(dir=target.parent, prefix=".cvr-stage-") as tmp:
        partial = Path(tmp) / "package.tmp"
        with zipfile.ZipFile(partial, "x", zipfile.ZIP_DEFLATED, compresslevel=3) as z:
            for p in sorted(source_files(folder)):
                entry = p.relative_to(folder).as_posix()
                check_bytes(entry.encode(), "archive entry")
                check(p)
                z.write(p, entry)
        with zipfile.ZipFile(partial) as z:
            bad = z.testzip()
            if bad:
                raise SystemExit(f"ZIP verification failed at {bad}")
        digest = sha(partial)
        # Publish without replacing another packager's result.
        if os.name == "nt":
            partial.rename(target)
        else:
            os.link(partial, target)
    print(digest, target.name, flush=True)


def add_r158(core, tmp, tool, game, upstream, neural):
    """Select data only. The 2.50 loader and executable-specific code stay in place."""
    base = "cyberpunkvrport/"
    vr = base + "archive/cyberpunkvrport.archive"
    xml = base + "config/input/CyberpunkVRPort_ScannerHud.xml"
    helper = base + "nvngx.dll_dlssnr.dll"
    nr = "bin/x64/nvngx_dlssnr.dll"
    expected = {
        xml: "5A3C501A59B27551D905EE28C18E0136D0D4393B4F359880127A856167F1F21A",
        helper: "C53EBDD880FFEDE4C79383203EA226D214BD141FD322DC000BABD766A0CECE85",
        nr: "CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED",
    }
    # Use named entries only. The optics builder independently verifies the source archive.
    original = tmp / "original" / "cyberpunkvrport.archive"
    with zipfile.ZipFile(upstream) as src:
        for key in [vr, xml, helper] + ([nr] if neural else []):
            dest = original if key == vr else core / key
            dest.parent.mkdir(exist_ok=True, parents=True)
            with src.open(key) as data, dest.open("xb") as target:
                shutil.copyfileobj(data, target)
            if key in expected:
                require(dest, expected[key])
    work = tmp / "optics"
    subprocess.run([sys.executable, "-B", ROOT.parent / "tools/optics_tests/build_compact_sights.py",
                    tool, original, game / "archive/pc/content/basegame_4_gamedata.archive", work], check=True)
    (core / vr).parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(work / "out/cyberpunkvrport.archive", core / vr)
    # Keep the Blender source out of the packed depot.
    mesh = Path("betapatch/vr_blade/hybrid.mesh")
    name = "betapatch_blade_protocol"
    dest = tmp / name / mesh
    dest.parent.mkdir(parents=True)
    for file in ("hybrid.mesh", "finish.mesh"):
        shutil.copyfile(ROOT / "models" / name / mesh.parent / file, dest.parent / file)
    wk(tool, "pack", tmp / name, "-o", (core / CELLAR).parent)
    if not ((core / CELLAR).parent / (name + ".archive")).is_file():
        raise SystemExit("Missing Blade Protocol mesh archive")
    shutil.copyfile(ROOT.parent / "LICENSE", core / base / "LICENSE-port.txt")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--game", required=True, type=Path)
    p.add_argument("--wk", required=True, type=Path)
    p.add_argument("--out", required=True, type=Path, help="New output directory")
    p.add_argument("--mods", type=Path, help="Read-only MO2 mods directory")
    p.add_argument("--addon", action="append", default=[], help="Optional patch name from addons.json, or all")
    p.add_argument("--dll", type=Path, help="Use a locally built DLL in place of the included build")
    p.add_argument("--upstream", required=True, type=Path, help="Unmodified VR Port 0.3.1.5 release ZIP")
    p.add_argument("--with-neural", action="store_true", help="Include the optional NVIDIA runtime for local use")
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
    runtime = read("runtime.json")
    originals = core_manifest(ROOT, runtime)
    for rel, digest in runtime.items():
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
        for rel, digest in originals.items():
            dest = core / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / "core" / rel, dest)
            require(dest, digest)
        if args.dll:
            shutil.copyfile(args.dll, core / DLL)
        check(core / DLL)
        wk(tool, "pack", model, "-o", (core / CELLAR).parent)
        if not (core / CELLAR).is_file():
            raise SystemExit("WolvenKit did not produce the item archive")
        print("Items", sha(core / CELLAR), flush=True)
        make_world(tool, game, tmp, core, wk, require)
        make_hands(tool, game, tmp, core, wk)
        make_audio(tool, game, tmp, core)
        add_r158(core, tmp, tool, game, args.upstream, args.with_neural)
        name = "CyberpunkVR-Port-Vs-Tweaks-2.50-r177-MO2.zip"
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
