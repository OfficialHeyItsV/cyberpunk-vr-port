"""Build a local, independent MO2 override from the user's installed Aftermath 1.0.1."""
import argparse
from hashlib import sha256
from pathlib import Path

def patch(mod: Path, output: Path) -> None:
    path = Path("r6/scripts/Aftermath/AftermathSystem.reds")
    source = (mod / path).read_bytes()
    if sha256(source).hexdigest() != "7b2d53eb532ea96470fe400a469d18167866a38192b8e7558b1c96fb920ca33f":
        raise ValueError("Aftermath source differs from 1.0.1. Review changes before patching.")
    before = b"let nOrg: Int32 = this.cfg.pieces ? wantOrg : 0;"
    after = b"let nOrg: Int32 = this.cfg.pieces && NotEquals(mode, AFLaunch.Melee) ? wantOrg : 0;"
    assert source.count(before) == 1
    result = source.replace(before, after)
    target = output / path
    if target.resolve() == (mod / path).resolve():
        raise ValueError("Choose a separate output mod folder.")
    target.parent.mkdir(parents=True, exist_ok=True)
    with target.open("xb") as script:
        script.write(result)

if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("aftermath", type=Path, help="Aftermath 1.0.1 mod folder")
    cli.add_argument("output", type=Path, help="New MO2 mod folder to enable after Aftermath")
    args = cli.parse_args()
    patch(args.aftermath, args.output)
