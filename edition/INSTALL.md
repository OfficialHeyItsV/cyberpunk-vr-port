# Install the r157 Beta Patch

See [all changes since r148](RELEASE-157.md). The r157 ZIP includes the updated native plugin and the matching world-consumption script. Install the full overlay together.

This is an unofficial fan-made patch for Cyberpunk 2077 PC **2.50**. It requires [Cyberpunk VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep the matching loader. Game 2.51 and newer port binaries use a different build.

## Install from the release

1. Back up your active profile. Confirm the game starts in VR with the 0.2.8.5 port and an active OpenXR runtime.
2. Use 2.50-compatible versions of RED4ext, redscript, Cyber Engine Tweaks, Codeware, ArchiveXL and TweakXL. Follow each mod’s own prerequisites.
3. Close the game. Use a clean overlay so the previous drink archive cannot remain active after an upgrade.
4. Download **[CyberpunkVR-2.50-r157-MO2.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r157/CyberpunkVR-2.50-r157-MO2.zip)** from the release assets. GitHub’s automatic source archives are for developers.
5. In MO2, choose **Install a new mod from an archive**, choose the ZIP, and enable it at higher priority than the base port. If upgrading, use a fresh mod entry and disable the prior Beta Patch and overlapping standalone Eating and Drinking scripts. Keep one active copy of each VRConsume script. The r157 plugin and `VRWorldConsume.reds` must come from the same installation.
6. Launch through your manager. Check a can, a bottle and a lidded coffee. Open one, take a sip, set it down and recover it. The remaining drink should stay with that object. Pull another unused item and release grip over either shoulder to stow it. Open the scanner and hold right trigger while looking away to check target lock.

Other managers must deploy all four folders at the game root and let the patch win file conflicts. Check for `archive`, `bin`, `cyberpunkvrport` and `r6` alongside the existing folders. The patch does not replace the base loader. Manager-specific deployment rules vary. The optional integrations are available [separately](README.md#optional-integrations).

To roll back, disable the overlay and restore the previous profile and mod order.

## Build the public ZIP from source

Use Windows x64, Git, Python 3.11 or later and WolvenKit CLI. The packaging pipeline uses the included native plugin. Supply a new output directory and replace the example paths below.

```powershell
git clone --branch cp2077-2.50-r157 https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 -B edition/package.py --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --out "D:\Builds\r157-public"
```

Use `--mods "D:\MO2\mods"` to verify the original port’s files. That check looks for the folder `CyberpunkVRPort-0.2.8.5`. The packaged assets include the mod’s own models, game-derived resources for this patch, the scripts and the native plugin. Install the game and the 0.2.8.5 loader separately.

## Rebuild the native plugin

For a native build use the pinned submodules, Windows x64 MSVC tooling, CMake, Rust and the [project build instructions](../CONTRIBUTING.md). The workspace pins Rust 1.93.0. The r157 DLL includes the scanner, melee and consumable updates. See the [native build notes](BACKPORT-030.md).

```powershell
git submodule update --init --recursive
Set-Location rust
cargo xtask build --config Release
Set-Location ..
```

Pass `--dll` with the path to the rebuilt plugin when running the packaging command. The output from the generic upstream distribution task does not contain the full edition overlay. The [test commands and scope](README.md#development-and-checks) cover the native logic and item stages. Archive timestamps, WolvenKit packing and local toolchains can change binary hashes across rebuilds.

## What the release contains

- [Native source](../rust/crates), [scripts and bundled runtime](core), [cooked item models and materials](models) and [packaging code](package.py).
- [Item hashes](resources.json), [runtime hashes](runtime.json), [world record selection](world_items.py), [controls](README.md#controls) and [credits and asset terms](CREDITS.md).

Run `py -3 -B edition/tests/beverages.py` from the repository root to verify the item files. The private viewer, working scenes and MO2 profiles stay outside the ZIP.
