# Cyberpunk VR for game 2.50

**r125** runs on the [0.2.8.5 release](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) of the VR port. Use the `cyberpunk-2.50` branch. This branch starts at [50d005d9](https://github.com/dariulone/cyberpunk-vr-port/commit/50d005d9b7ebc5b84e8a1c8892eef413eafcf67f). The game reports version 2.5. Never apply the 2.51 offsets or replace the loader with 0.2.9.

[Controls](#controls) · [Items](CATALOG.md) · [Feature register](FEATURES.md) · [History](HISTORY.md) · [Backports](#backports) · [Add-ons](#optional-integrations) · [Attribution](CREDITS.md)

## Build an MO2 package

Install the upstream port for game 2.50 and verify it works first. Install [Python 3.11 or later](https://www.python.org/downloads/windows/), [WolvenKit CLI](https://github.com/WolvenKit/WolvenKit/releases) and [Git for Windows](https://gitforwindows.org/). The package was tested with Python 3.12 and WolvenKit 9.1.1. Use a short folder name on Windows.

1. In MO2 install the original 0.2.8.5 release as `CyberpunkVRPort-0.2.8.5`. Keep the port's `cyberpunkvrport` directory at mod root. With Root Builder, the loader files go under `root/bin/x64`. Keep a backup of your working installation.
2. Use the game-compatible versions of redscript, Codeware and Cyber Engine Tweaks for the script bridge and Lua integrations. Additional dependencies belong to the optional mods below. For the corresponding high-resolution can, cup and bottle textures, install [Classic Drinks 1.3](https://www.nexusmods.com/cyberpunk2077/mods/12968) and [Improved Bottles and Tableware 0.2](https://www.nexusmods.com/cyberpunk2077/mods/14672). The public materials use the normal game depot paths so these textures can be resolved from the installed game and overrides.
3. Run the following in PowerShell. Substitute your own paths and use a new output directory.

```powershell
git clone --branch cyberpunk-2.50 --single-branch https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 edition/package.py --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --mods "D:\MO2\mods" --out "D:\VR-pack-r125"
```

4. Install **Beta patch UPDATED.zip** through MO2. Enable it at higher priority than the original VR port so the new plugin wins. The package already contains `r6/scripts/VRConsume/VRConsume.reds`. Disable an older standalone Eating and Drinking patch if it overrides that script. Keep a single winning copy at that path. Check that the winning DLL is `cyberpunkvrport/cyberpunkvrport.dll` and the archive is `archive/pc/mod/vr_cellar_r123.archive`. The item filename stays at r123 because r124 and r125 change controls and feedback.
5. Start the game through MO2 with an active OpenXR runtime. For rollback disable the overlay and optional patches and restore the prior load order.

The packager reads the game and mod folders. It writes new ZIPs without installing them. It verifies stock hashes when `--mods` is supplied, packs [898 item resources](resources.json) and extracts 236 distinct audio sources into 241 checked sound files. It includes the six supplemental archives, 165 shader overrides, the r125 DLL, input XML, CET and redscript files. The seven unchanged files listed alongside the base DLL in [stock.json](stock.json) come from 0.2.8.5. [runtime.json](runtime.json) pins the distributed files. WolvenKit may generate different archive hashes on separate runs. Compare the extracted resource hashes.

## Controls

A short pulse marks entry into an interaction area. A stronger pulse confirms an action. Both are stronger in r125 and use the existing haptics settings. Move away and back to feel a new entry cue. Release trigger between actions.

**To drop a carried item, squeeze grip on that hand and let go when you want it to fall.** Keep squeezing to carry it through a throwing motion. The first release after a pickup keeps the item in your hand. Caps and detached covers fall when you release trigger.

| Action | Controls |
| --- | --- |
| Open a can | Hold the can in the right hand. Touch the tab with the left hand and press left trigger. |
| Open a bottle, jar, tube or sealed nozzle | Touch the top, cork or tear tab with the free hand and press its trigger. Release trigger to discard the detached piece. |
| Chips, beans, fish, jerky and other finger foods | Hold the pack in the left hand. Use right trigger to tear it if sealed. Release, then use right trigger near the contents for one portion. Bring it to your mouth. |
| Sushi | Hold the tray on the left. Point the right hand at an uneaten piece and press right trigger. Eat all six in any order. |
| Bite or sip | Bring the exposed end to the mouth and pull it away between portions. First contact starts the effect. Completion spends one inventory unit. |
| Set down or resume | Squeeze and release grip with the container upright to set it down. Squeeze grip near it to pick it back up before it expires. Some two-handed items need a specific hand. Squeeze and release grip on an uneaten portion to return it to its container. |
| Neck healing slot | Grip near the front of the neck to draw. Squeeze and release grip again to stow. For an inhaler press trigger near the mouthpiece. For an injector withdraw the tip, then make tip-first contact with the body. Trigger cannot inject. |
| Black Lace, AssKick and Oxy Booster | Bring the nozzle to the mouth and press right trigger. Squeeze and release grip to drop the spent device. |
| Health Booster | Hold the case in the left hand. Right trigger removes the cover. Release it, then press right grip at the syringe. Squeeze and release left grip to drop the case. Withdraw the tip and press against the body or an arm. Squeeze and release right grip to drop the syringe. |
| Capacity Booster, RAM Jolt, Stamina Booster | Right trigger lifts the lid. Release and press again at the pills. Take the handful together. |
| Ol’ Donkey and RAM Nugs | Right trigger tears the pouch. Take one pill or three separate nuggets with new trigger presses. |
| Jellytricity | Left trigger removes the cap. Take three sips. |
| Other pill doses | Take both prototype pills or the three other pills together. |
| Pitorro | Hold the handle on the left and bring the right-hand nozzle to your mouth. Press and release right trigger for each of three sips. Squeeze and release left grip to drop the keg and return the nozzle. |

The pickup and mouth cues use the current hand and model transforms. A press started outside an opening area does not count as a fresh press on entering it. The game can refuse consumption during restricted states.

## Backports

r108 ported selected fixes from [0.2.9](https://github.com/dariulone/cyberpunk-vr-port/commit/d0b863bac1396244467a9dfdf0a5f15b80a8b8e4) into 2.50. The 2.51 Smart-Link and ricochet changes were excluded.

| ID | Change |
| --- | --- |
| MEL-34 | Restore Flash, Thunderclap and Relic leap behaviour. |
| INP-04 | Preserve a two-hand hold through a left stick click. |
| CHD-01 | Route the cyberware chord through game activation. |
| CAM-06 | Match the view rotation to moving vehicle turrets. |
| VEH-02 | Correct the backward-facing bike view after a crash. |
| RLD-11 | Preserve the hand-held drum during reloads. |
| WPN-01 | Carry over the Lexington feedback adjustment. |
| FG-01 | Correct frame generation recreation. |

## Optional integrations

Pass `--addon "Computer Anywhere - VR Patch"` or another exact key from [addons.json](addons.json). Repeat the option for multiple entries. Use `--addon all` only with all matching inputs. Install each resulting ZIP separately above its prerequisite. The five integrations with file patches require Git and the exact original versions in the MO2 mods directory. When an input differs the tool stops before creating an incompatible overlay.

| Integration | Purpose |
| --- | --- |
| DigitalVixen Core | Body targeting, hit response and deflection integration. |
| Neuralware – Chipware Expansion | A counted draw restores neural capacity on a cooldown. |
| Enhanced Kerenzikov | End the effect with a held left stick click. |
| Takedowns | Adapt prompt input. |
| Trauma Team International – Premium Coverage | Fit rescue videos to the VR view. |
| Preem Weaponsmith 2.0 | Align the picker window. |
| Tutorial Popups | Adapt tutorial display in VR. |
| Drug Dealer | Correct pages and notification scale. |
| Cyberware EX | Activate overclock while scanning. |
| CyberFall Wallrunning Mod Menu | Separate Native Settings UI controls for wall jumps. |
| 1st Night City Bank | Fill the terminal background. |
| Radial Menu Upgrade | Integrate the Computer entry. |
| Computer Anywhere | Project the terminal and support hand pointing. |
| Virtual Atelier | Pointer drag and zoom. Applies a patch to the matching original. |
| Redscript Configuration Framework | Adjust hub size and dropdowns using a patch. |
| Ping | Patch the pop-out settings panel. |
| Sanguine | Apply stereo blood-pool changes to the original plugin and shaders. |
| Stamina Penalties | Add depletion and wall-running rules with a Reflex Engine UI patch. |

## Development and checks

The [Rust handler](../rust/crates/cvr-ffi/src/mechanics/consume.rs), [model lookup](../rust/crates/cvr-ffi/src/mechanics/consume_data.rs), [host geometry](../rust/crates/cvr-host/src/consume.rs) and [script bridge](core/r6/scripts/VRConsume/VRConsume.reds) work together. The base release supplies the remaining SDK and engine components. Follow the upstream [build instructions](../CONTRIBUTING.md) with the 0.2.8.5 submodules and Windows x64 toolchain if rebuilding the plugin. Build the Release target `cyberpunkvrport_stereo`, then pass the result via `--dll`. Keep the checked-in runtime intact while validating a local build.

```powershell
py -3 -B edition/tests/exercise.py
cargo test --locked --manifest-path rust/Cargo.toml -p cvr-host -p cvr-input
```

r125 passed 44 interaction tests, 33 host tests and 47 input tests. The Windows build retained all 2,999 exported names and ordinals, 759 imports, 568 native names and 62 embedded shaders. The older 176-entry checklist uses updated expected wording for two anonymized menu strings. Automated tests use simulated hand poses. A live headset pass is still needed for controller reach, haptic strength, grip comfort and visual appearance.

### Headset smoke test

Hold grip on a drink and check that it stays in hand until release. Pick it back up and check that releasing the pickup grip keeps it in hand. Try a tab, a cork and a pill bottle. Check for one entry pulse, a separate opening pulse and no response to a held trigger when entering range. Take the syringe, drop the case, touch the body and drop the empty syringe. Try all six sushi pieces, a partial drink set down and recovered, and the three keg sips. Check normal wheel, movement, hand tracking, smoking and scene transitions afterward.
