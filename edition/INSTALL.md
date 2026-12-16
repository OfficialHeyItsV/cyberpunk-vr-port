# Install the r138 Beta Patch

The published ZIP and the tagged source below are r138. The [r144 test build](BEVERAGES-144.md) has its own drink assets. The two drink dependencies in step 3 apply only to r138.

This is an unofficial fan-made patch for Cyberpunk 2077 PC **2.50**. It requires [Cyberpunk VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep the matching loader. Game 2.51 and newer port binaries use a different build.

## Install from the release

1. Back up your active profile. Confirm the game starts in VR with the 0.2.8.5 port and an active OpenXR runtime.
2. Use 2.50-compatible versions of RED4ext, redscript, Cyber Engine Tweaks, Codeware, ArchiveXL and TweakXL. Follow each mod’s own prerequisites.
3. Install and enable [Classic Drinks 1.3](https://www.nexusmods.com/cyberpunk2077/mods/12968?tab=description) and [Improved Bottles and Tableware 0.2](https://www.nexusmods.com/cyberpunk2077/mods/14672?tab=description). The public ZIP reads 39 texture maps from these mods at their original paths. Keep them enabled. Missing maps can make drinks appear black.
4. Download **[CyberpunkVR-2.50-r138-MO2.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r138/CyberpunkVR-2.50-r138-MO2.zip)** from the release assets. GitHub’s automatic source archives are for developers.
5. In MO2, choose **Install a new mod from an archive**, choose the ZIP, and enable it at higher priority than the base port. If upgrading, use a fresh mod entry and disable the prior Beta Patch and overlapping standalone Eating and Drinking scripts. Keep one active copy of each VRConsume script.
6. Launch through your manager. Check a can, a bottle and a lidded coffee. Open one, take a sip, set it down and recover it. The remaining drink should stay with that object.

Other managers must deploy all four folders at the game root and let the patch win file conflicts. Check for `archive`, `bin`, `cyberpunkvrport` and `r6` alongside the existing folders. The patch does not replace the base loader. Manager-specific deployment rules vary. The optional integrations are available [separately](README.md#optional-integrations).

To roll back, disable the overlay and restore the previous profile and mod order. Restore the earlier drink mods as well if they were changed.

## Build the public ZIP from source

Use Windows x64, Git, Python 3.11 or later and WolvenKit CLI. The packaging pipeline uses the included native plugin. You can build the public package without copying the external textures. Supply a new output directory and replace the example paths below.

```powershell
git clone --branch cp2077-2.50-r138 https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 -B edition/package.py --external-drinks --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --out "D:\Builds\r138-public"
```

Use `--mods "D:\MO2\mods"` to verify the original port’s files. That check looks for the folder `CyberpunkVRPort-0.2.8.5`. The packaged assets include the mod’s own models, game-derived resources for this patch, the scripts and the native plugin. The game and both required drink mods remain separate. The [private build](README.md#build-an-mo2-package) instead copies the 39 maps into a local archive for personal use. Do not redistribute that private ZIP.

## Rebuild the native plugin

For a native build use the pinned submodules, Windows x64 MSVC tooling, CMake, Rust and the [project build instructions](../CONTRIBUTING.md). The workspace pins Rust 1.93.0. The distributed r136 DLL used Rust 1.100.0. The r137 and r138 changes were asset updates.

```powershell
git submodule update --init --recursive
Set-Location rust
cargo xtask build --config Release
Set-Location ..
```

Pass `--dll` with the path to the rebuilt plugin when running the packaging command. The output from the generic upstream distribution task does not contain the full edition overlay. The [test commands and scope](README.md#development-and-checks) cover the native logic and item stages. Archive timestamps, WolvenKit packing and local toolchains can change binary hashes across rebuilds.

## What the release contains

- [Native source](../rust/crates), [scripts and bundled runtime](core), [cooked item assets](models), [public material remapping](external_drinks.py) and [packaging code](package.py).
- [Texture manifest](drink-maps.json), [original runtime hashes](runtime.json), [world record selection](world_items.py), [controls](README.md#controls), [credits and individual asset terms](CREDITS.md).
- The public package rewrites 32 material instances to use the two external packs. The local review viewer, reference rig, Blender working scenes, base game, third-party drink archives and manager profiles are outside the release.
