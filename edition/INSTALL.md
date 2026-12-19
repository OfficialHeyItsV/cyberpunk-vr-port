# Install the r166 Beta Patch

See [changes since r160](RELEASE-166.md) and [the r160 release](RELEASE-160.md). Install the complete overlay to get the matching plugin, lock marker and audio files.

This is an unofficial fan-made patch for Cyberpunk 2077 PC **2.50**. It requires [Cyberpunk VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep the matching loader. Game 2.51 and newer port binaries use a different build.

## Install from the release

1. Back up your active profile. Confirm the game starts in VR with the 0.2.8.5 port and an active OpenXR runtime.
2. Use 2.50-compatible versions of RED4ext, redscript, Cyber Engine Tweaks, Codeware, ArchiveXL and TweakXL. Follow each mod’s own prerequisites.
3. Close the game. Use a clean overlay so the previous drink archive cannot remain active after an upgrade.
4. Download **[CyberpunkVR-2.50-r166-MO2.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/CyberpunkVR-2.50-r166-MO2.zip)** from the release assets. GitHub’s automatic source archives are for developers.
5. In MO2, choose **Install a new mod from an archive**, choose the ZIP, and enable it at higher priority than the base port. If upgrading, use a fresh mod entry and disable the prior Beta Patch and overlapping standalone Eating and Drinking scripts. Keep one active copy of each VRConsume script. The r166 plugin and `VRWorldConsume.reds` must come from the same installation.
6. Launch through your manager. Check a can, a bottle and a lidded coffee. Open one, take a sip, set it down and recover it. The remaining drink should stay with that object. Pull another unused item and release grip over either shoulder to stow it. Open the scanner and hold right trigger while looking away to check target lock.

**Optional for Clear Screens 1.1.1 users.** Install [VR Sights Compatibility](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/Clear-Screens-VR-Sights-Compatibility-r166.zip) as a separate MO2 mod in the VR profile. Let it win the conflict with Clear Screens. It disables the exposure correction and preserves the other screen assets. Some screens may appear brighter. Disable it to restore the original pass. See [source and build instructions](compatibility/clear-screens/README.md).

Other managers must deploy all four folders at the game root and let the patch win file conflicts. Check for `archive`, `bin`, `cyberpunkvrport` and `r6` alongside the existing folders. The patch does not replace the base loader. Manager-specific deployment rules vary. The optional integrations are available [separately](README.md#optional-integrations).

[Optional downloads](RELEASE-166.md#optional-mo2-downloads) include separate Drug Dealer, Neuralware duration and Enhanced Kerenzikov patches. Keep one copy of each integration and give it priority over its prerequisite. The Neuralware duration patch can coexist with the separate Neuralware smoking integration. See [Aftermath instructions](optional/Aftermath%20-%20VR%20Melee%20Patch/README.md) to build the version-specific override locally.

To roll back, disable the overlay and restore the previous profile and mod order.

## Build the public ZIP from source

Download the [upstream 0.3.1.5 release ZIP](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.1.5) as a build input. Keep it outside MO2. The packaging script selects its data archive, scanner XML and neural rendering bridge. It keeps the 2.50 executable hooks and the existing loader. The public package omits the optional NVIDIA neural rendering runtime. For local use, pass `--with-neural` to include the matching runtime from that ZIP.

Use Windows x64, Git, Python 3.11 or later and WolvenKit CLI. The packaging pipeline uses the included native plugin. Supply a new output directory and replace the example paths below.

```powershell
git clone --branch cp2077-2.50-r166 https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 -B edition/package.py --upstream "D:\Downloads\VR-Port-0.3.1.5.zip" --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --out "D:\Builds\r166-public"
```

Use `--mods "D:\MO2\mods"` to verify the original port’s files. That check looks for the folder `CyberpunkVRPort-0.2.8.5`. The packaged assets include the mod’s own models, game-derived resources for this patch, the scripts and the native plugin. Install the game and the 0.2.8.5 loader separately.

## Rebuild the native plugin

For a native build use the pinned submodules, Windows x64 MSVC tooling, CMake, Rust and the [project build instructions](../CONTRIBUTING.md). The workspace pins Rust 1.93.0. The production DLL was built with Rust 1.100.0. The component tests also build with the pinned toolchain. The r166 DLL adds the melee, locomotion, healing and rendering changes described in the [release notes](RELEASE-166.md). The public installer uses the r160 asset set plus the Flash lock archive and companion audio. See the [native build notes](BACKPORT-030.md).

```powershell
git submodule update --init --recursive
rustup toolchain install 1.100.0 --profile minimal
Set-Location rust
$env:RUSTUP_TOOLCHAIN = "1.100.0"
cargo xtask build --config Release
Set-Location ..
```

Pass `--dll` with the path to the rebuilt plugin when running the packaging command. The output from the generic upstream distribution task does not contain the full edition overlay. The [test commands and scope](README.md#development-and-checks) cover the native logic and item stages. Archive timestamps, WolvenKit packing and local toolchains can change binary hashes across rebuilds.

## What the release contains

- [Native source](../rust/crates), [scripts and bundled runtime](core), [cooked item models and materials](models) and [packaging code](package.py).
- [Item hashes](resources.json), [runtime hashes](runtime.json), [world record selection](world_items.py), [controls](README.md#controls) and [credits and asset terms](CREDITS.md).

Run `py -3 -B edition/tests/beverages.py` from the repository root to verify the item files. The private viewer, working scenes and MO2 profiles stay outside the ZIP.

## Input verification

The XML comparison test accepts `CVR_INPUT_GAME` pointing to a local fixture containing `r6/config` and `red4ext/plugins/cyberpunkvrport/config/input`. Set `CVR_INPUT_REFERENCE` to the directory containing the two legacy C++ outputs. Set `CVR_INPUT_BINDING_COUNT` to their binding count, 18 for the original PhotoMode XML and the updated ScannerHud XML.

## Flash lock assets

The installer uses the cooked marker and a companion WAV in [core](core). The game plays its own Mantis charge event during a lock. [build_flash_lock.py](build_flash_lock.py) generates the ring geometry, material overrides and a synthesized cue for modders who want to edit the assets.

Export the port's `vr_finisher_marker.ent` and `vr_finisher_marker.mesh` as WolvenKit JSON into a folder named `mesh`. Export the four `pounce_ready_*.mi` materials into its sibling `lock_mat`. Run the generator from the repository root.

```powershell
py -3 edition/build_flash_lock.py D:/Work/mesh D:/Work/lock/vrport/ui D:/Work/flash_ready.wav
```

Use WolvenKit to convert the resulting JSON files back to game resources. Pack the six resources under `vrport/ui` in `vr_flash_lock.archive`. These steps are only needed to change the marker.
