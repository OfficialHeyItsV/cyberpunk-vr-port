# Cyberpunk VR for game 2.50

**r127** runs on the [0.2.8.5 release](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) of the VR port. Use the `cyberpunk-2.50` branch. This branch starts at [50d005d9](https://github.com/dariulone/cyberpunk-vr-port/commit/50d005d9b7ebc5b84e8a1c8892eef413eafcf67f). The game reports version 2.5. Never apply the 2.51 offsets or replace the loader with 0.2.9.

[Controls](#controls) · [Items](CATALOG.md) · [Feature register](FEATURES.md) · [History](HISTORY.md) · [Backports](#backports) · [Add-ons](#optional-integrations) · [Attribution](CREDITS.md)

## Build an MO2 package

Install the upstream port for game 2.50 and verify it works first. Install [Python 3.11 or later](https://www.python.org/downloads/windows/), [WolvenKit CLI](https://github.com/WolvenKit/WolvenKit/releases) and [Git for Windows](https://gitforwindows.org/). The package was tested with Python 3.12 and WolvenKit 9.1.1. Use a short folder name on Windows.

1. In MO2 install the original 0.2.8.5 release as `CyberpunkVRPort-0.2.8.5`. Keep the port's `cyberpunkvrport` directory at mod root. With Root Builder, the loader files go under `root/bin/x64`. Keep a backup of your working installation.
2. Use the game-compatible versions of redscript, Codeware and Cyber Engine Tweaks for the script bridge and Lua integrations. Additional dependencies belong to the optional mods below. For the corresponding high-resolution can, cup and bottle textures, install [Classic Drinks 1.3](https://www.nexusmods.com/cyberpunk2077/mods/12968) and [Improved Bottles and Tableware 0.2](https://www.nexusmods.com/cyberpunk2077/mods/14672). The public materials use the normal game depot paths so these textures can be resolved from the installed game and overrides.
3. Run the following in PowerShell. Substitute your own paths and use a new output directory.

```powershell
git clone --branch cyberpunk-2.50 --single-branch https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 edition/package.py --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --mods "D:\MO2\mods" --out "D:\VR-pack-r127"
```

4. Install **Beta patch UPDATED.zip** through MO2. Enable it at higher priority than the original VR port so the new plugin wins. The package already contains `r6/scripts/VRConsume/VRConsume.reds`. Disable an older standalone Eating and Drinking patch if it overrides that script. Keep a single winning copy at that path. Keep the plugin, both item archives (vr_cellar_r123 and vr_pour_r126) and the four VRConsume opening sounds together. The liquid archive keeps its old filename so an upgrade replaces the earlier copy.
5. Start the game through MO2 with an active OpenXR runtime. For rollback disable the overlay and optional patches and restore the prior load order.

The packager reads the game and mod folders. It writes new ZIPs without installing them. It verifies stock hashes when `--mods` is supplied, packs [898 item resources](resources.json) and extracts 236 distinct audio sources into 241 checked sound files. It includes the six existing supplemental archives, the liquid archive and an original can-opening sound, 165 shader overrides, the r126 DLL, input XML, CET and redscript files. The seven unchanged files listed alongside the base DLL in [stock.json](stock.json) come from 0.2.8.5. [runtime.json](runtime.json) pins the distributed files. WolvenKit may generate different archive hashes on separate runs. Compare the extracted resource hashes.

## Controls

Approach the top, seal or portion with your free hand. One strong pulse marks entry. Each press and release gives its own pulse. Move out and back in to feel the entry cue again.

**Press and release once to keep the object in hand. Press and release the same button again to let go.** Trigger handles caps, stoppers, lids, seals and food portions. Grip handles the case, syringe and other carried items. The equipped neck device is the exception. Hold grip continuously while using it and release once to stow it. An item selected from the wheel is already in hand. Squeeze and release grip once to put it down.

| Action | Controls |
| --- | --- |
| Open a can | Touch the tab with your left hand and press left trigger. The can cracks open once. The hinged tab stays attached. |
| Open a bottle, jar, tube or sealed nozzle | Press and release trigger at the top to take the detached piece. Press the same trigger again and let go to drop it. |
| Chips, beans, fish, jerky and other finger foods | Hold the pack in the left hand. Use right trigger to tear it if sealed, then repeat to discard the strip. Press and release right trigger near the contents. Bring the portion to your mouth or repeat the trigger action to return it. |
| Sushi | Hold the tray on the left. Point the right hand at an uneaten piece and press right trigger. Eat all six in any order. |
| Bite or sip | Bring the exposed end to the mouth and pull it away between portions. First contact starts the effect. Completion spends one inventory unit. |
| Set down or resume | Squeeze and release grip with the container upright to set it down. Squeeze grip near it to pick it back up before it expires. Some two-handed items need a specific hand. Use the same trigger again to return an uneaten portion. |
| Neck healing slot | Approach the neck for one pulse. Squeeze grip to draw the equipped device and feel a second pulse. Keep holding grip. For an inhaler press trigger at the mouth. For an injector move the tip clear and then press it against the body or an arm. Release grip once to feel the release pulse and stow either device. |
| Black Lace, AssKick and Oxy Booster | Bring the nozzle to the mouth and press right trigger. Squeeze and release grip to drop the spent device. |
| Health Booster | The case rests on the left palm with the lid facing out. Take and discard the cover with two right trigger cycles. Press and release right grip at the syringe. Squeeze and release left grip to drop the case. Withdraw the tip and make contact with the body or an arm. Squeeze and release right grip again to drop the syringe. |
| Capacity Booster, RAM Jolt, Stamina Booster | Take the lid with right trigger and repeat to discard it. Press right trigger again near the pills to take the handful. |
| Ol’ Donkey and RAM Nugs | Tear and discard the strip with two right trigger cycles. Take one pill or three individual nuggets with fresh trigger presses. |
| Jellytricity | Take and discard the cap with two left trigger cycles. Take three sips. |
| Other pill doses | Take both prototype pills or the three other pills together. |
| Pitorro | Hold the handle on the left and bring the right-hand nozzle to your mouth. Press and release right trigger for each of three sips. Squeeze and release left grip to drop the keg and return the nozzle. |

### Hand placement and liquids

The [171 grip profiles](holds.json) specify contact centres and half dimensions in millimetres. The thumb uses the hand rig’s flexion axes and an offset measured from the distal bone to the pad. The syringe keeps the index and middle fingers under its wings while the thumb pad faces the disk and follows its 28 mm stroke. Successful injection cues the built-in health monitor effect.

The [liquid lookup](../rust/crates/cvr-ffi/src/mechanics/consume_pours.rs) covers 94 containers. For 48 models including glassware, the liquid and the walls now use one mesh component for each nonempty sip stage. The liquid draws before the outer glass. Inset cross sections narrow toward the opening so displaced vertices stay within the lower wall profile. Waves are capped at 0.42 mm. The separate volumes for the other 46 opaque containers have extra wall clearance. The [fill data](fluids.json) lists the paths, bounds and three levels per vessel.

### Opening sounds

One sound plays when the tab opens or a closure separates. Releasing the piece and picking up a previously opened drink are silent. The bindings follow the closure on the model.

| Closure | Items | File |
| --- | ---: | --- |
| Hinged can tab | 24 | [Can crack](core/cyberpunkvrport/lua/VRConsume/can_open.wav) |
| Metal crown | 5 | [Bottle pop](core/cyberpunkvrport/lua/VRConsume/bottle_open.wav) |
| Cork or fitted stopper | 20 | [Stopper](core/cyberpunkvrport/lua/VRConsume/stopper_open.wav) |
| Threaded bottle cap | 10 | [Seal snap](core/cyberpunkvrport/lua/VRConsume/twist_open.wav) |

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
py -3 -B edition/tests/digits.py
cargo test --locked --manifest-path rust/Cargo.toml -p cvr-host -p cvr-input -p cvr-rig
```

r127 passed 54 interaction tests, 33 host tests, 47 input tests and 17 rig tests. The separate contact test uses captured hand chains, coupled finger closure and the constrained thumb solver on both hands. The Windows build retained all 2,999 exported names and ordinals, 759 imports, 568 native names and 62 embedded shaders. The older 176-entry checklist uses updated expected wording for two anonymized menu strings. The engine-enabled rig alone needs the native host symbols, so the release DLL is the integrated build check. A live headset pass is still needed for controller reach, haptic strength, grip comfort and visual appearance.

### Headset smoke test

With a capped bottle in hand, approach the cap and feel one strong cue. Check that trigger down and up each pulse and leave the cap in hand. Repeat and verify that only the second release drops it. Repeat with a medkit lid. Verify the syringe grip, plunger travel and healing flash. Check each equipped neck device for the approach, grip and first-release pulses. Open a tabbed can, crown, stopper and twist cap once each and listen for the four distinct sounds. Tilt a glass and a bottle before and after each sip. Check recovery of a dropped partial drink, the six sushi portions and three keg sips. Check wheel selection, movement, hand tracking and scene transitions afterward.
