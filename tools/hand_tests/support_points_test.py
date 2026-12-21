"""Check the two-hand poses shipped with the 2.50 edition against both readers."""
from pathlib import Path
import math
import re

ROOT = Path(__file__).resolve().parents[2]
PREFIX = 'CyberpunkVR_TwoHandGrip_'

# Port 0.2.8 replaced the generated 0.2.4 fore-end and trigger offsets with
# measured poses. A firearm can have different finger rotations at each hold.
FORWARD = 'ashura bat copperhead crusher grad hammer igla kanabo ma70 nekomata pozhar rasetsu tactician testera umbra zhuo'
REAR = 'ajax ashura bat copperhead crusher grad hammer igla kanabo kyubi masamune nekomata nowaki rasetsu umbra'
MAGAZINES = ('ajax copperhead crusher defender dian grad guillotine hercules kolac kyubi ma70 masamune '
             'nekomata nowaki osprey pozhar pulsar saratoga sidewinder sor22 umbra')
PISTOLS = set(('unity liberty lexington nue tamayura silverhand kenshin omaha burya nova quasar overture '
               'kappa yukimura chao metel grit ticon').split())
DIGITS = ('Thumb', 'Index', 'Middle', 'Ring', 'Pinky')
BONES = {f'LeftInHand{d}' for d in DIGITS} | {
    f'LeftHand{d}{n}' for d in DIGITS for n in (1, 2, 3) if (d, n) != ('Thumb', 3)
}


def limits(path, holds, candidates):
    text = (ROOT / path).read_text(encoding='utf-8')
    def value(name):
        return int(re.search(rf'\b{name}\b(?:\s*:\s*usize)?\s*=\s*(\d+)', text)[1])
    return value(holds), value(candidates)


def pose(path):
    wrist, fingers = None, {}
    for line in path.read_text(encoding='utf-8').splitlines():
        if not line.startswith(('F ', 'W ')):
            continue
        parts = line.split()
        joint = parts[0] == 'F'
        assert len(parts) == (6 if joint else 8), (path, line)
        values = tuple(map(float, parts[2 if joint else 1:]))
        assert all(map(math.isfinite, values)), (path, line)
        # Include rounding in poses stored with three fractional digits.
        assert abs(math.hypot(*values[-4:]) - 1) < 0.001, (path, line)
        if joint:
            assert parts[1] not in fingers, (path, line)
            fingers[parts[1]] = values
        else:
            assert wrist is None, path
            wrist = values[:3]
    assert wrist and fingers.keys() == BONES, (path, fingers.keys() ^ BONES)
    return wrist, fingers


def check(folder):
    files = {p.stem.removeprefix(PREFIX): p for p in folder.glob(PREFIX + '*.ini')}
    primary = {name for name in files if '@' not in name}
    assert len(primary) == 68 and PISTOLS <= primary, (len(primary), PISTOLS - primary)
    expected = {f'katana@h{mm}' for mm in range(140, 266, 25)}
    for suffix, bases in [('z_forward', FORWARD), ('z_rear', REAR), ('mag', MAGAZINES)]:
        expected.update(f'{base}@{suffix}' for base in bases.split())
    assert files.keys() - primary == expected, (files.keys() - primary) ^ expected
    rust = limits('rust/crates/cvr-rig/src/vrik/two_hand.rs', 'MAX_HOLDS', 'MAX_CAND')
    cpp = limits('src/Anim/TwoHandGrip.cpp', 'kMaxHolds', 'kMaxCand')
    assert len(files) < min(rust[0], cpp[0])
    poses = {name: pose(file) for name, file in files.items()}
    for name in expected:
        base = name.split('@')[0]
        assert base in primary and base not in PISTOLS, name
        # Melee handle offsets reuse the primary finger pose.
        if base in ('katana', 'bat', 'kanabo', 'hammer'):
            assert poses[name][1] == poses[base][1], name
    for base in primary:
        alts = sorted(name for name in expected if name.startswith(base + '@'))
        # The shipping Rust solver selects all six katana offsets. The C++
        # fallback fits the fore-end sets but truncates the katana list.
        assert 1 + len(alts) <= rust[1], (base, alts)
        if base != 'katana':
            assert 1 + len(alts) <= cpp[1], (base, alts)
        if base + '@mag' in alts:
            assert alts[0] == base + '@mag', base
        assert len({poses[k][0] for k in [base, *alts]}) == 1 + len(alts), base


if __name__ == '__main__':
    check(ROOT / 'mods/config')
    print('PASS 68 primary poses, 31 fore-end holds, 21 magazines and six katana offsets')
