# CyberpunkVR Port - V's Tweaks · PC 2.50

**[r178 wallrunning](RELEASE-178.md)** · **[r177 wrist link](RELEASE-177.md)** · **[r176 physical shards](RELEASE-176.md)** · **[r175 katana executions](RELEASE-175.md)** · **[r174 blade contacts, hand motion and stability](RELEASE-174.md)** · **[r173 tracking, blade contacts and session safety](RELEASE-173.md)** · **[r172 reflections, knife executions and impact sounds](RELEASE-172.md)** · **[r171 tracking and session reliability](RELEASE-171.md)** · **[r170 gesture finishers, wall movement and lunge landings](RELEASE-170.md)** · **[r169 gesture finishers, wall jumps and katana heat](RELEASE-169.md)** · **[r167 Hybrid mode, wall jumps and finishers](RELEASE-167.md)** · **[r166 traversal, combat and rendering](RELEASE-166.md)** · **[r160 leap lock and ceiling traversal](RELEASE-160.md)** · [r159 Mantis Blade traversal](RELEASE-159.md) · [r158 controls, optics and validation](RELEASE-158.md) · [r157 scanner and eye tracking](SCANNER-157.md) · [r156 camera and vehicle quickhacking](SCANNER-156.md) · [r155 scanner and quickhacking](SCANNER-155.md) · [r154 hammers and hand combat](CONTACT-154.md) · [r153 katana and cyberware tests](CONTACT-153.md) · [r152 katana fixes](CONTACT-152.md) · [r151 fixes](CONTACT-151.md) · [r150 controls](INJECTOR-150.md) · [Pulling and stowing items](PICKUP-149.md)

**[Download the r178 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r178/CyberpunkVR-Port-Vs-Tweaks-2.50-r178-MO2.zip)** · [Installation](INSTALL.md) · [Previous release](RELEASE-177.md)

**[r178](INSTALL.md)** runs on the [0.2.8.5 release](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) of the VR port. Use the `cyberpunk-2.50` branch. This branch starts at [50d005d9](https://github.com/dariulone/cyberpunk-vr-port/commit/50d005d9b7ebc5b84e8a1c8892eef413eafcf67f). The game reports version 2.5. Never apply the 2.51 offsets or replace the loader with 0.2.9.

[Controls](#controls) · [Items](CATALOG.md) · [Feature register](FEATURES.md) · [History](HISTORY.md) · [Backports](#backports) · [Add-ons](#optional-integrations) · [Attribution](CREDITS.md)

## Build an MO2 package

Install the upstream port for game 2.50 and verify it works first. Install [Python 3.11 or later](https://www.python.org/downloads/windows/), [WolvenKit CLI](https://github.com/WolvenKit/WolvenKit/releases) and [Git for Windows](https://gitforwindows.org/). The package was tested with Python 3.12 and WolvenKit 9.1.1. Use a short folder name on Windows.

1. In MO2 install the original 0.2.8.5 release as `CyberpunkVRPort-0.2.8.5`. Keep the port's `cyberpunkvrport` directory at mod root. With Root Builder, the loader files go under `root/bin/x64`. Keep a backup of your working installation.
2. Enable 2.50-compatible versions of RED4ext, redscript, Codeware, Cyber Engine Tweaks, ArchiveXL and TweakXL. Check the requirements for any optional integrations you use.
3. Download the [upstream 0.3.1.5 ZIP](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.1.5) for the packager. Keep the 0.2.8.5 loader installed. Run the following in PowerShell. Substitute your own paths and use a new output directory.

```powershell
git clone --branch cyberpunk-2.50 --single-branch https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
Set-Location cyberpunk-vr-port
py -3 edition/package.py --upstream "D:\Downloads\VR-Port-0.3.1.5.zip" --wk "D:\Tools\WolvenKit.CLI.exe" --game "D:\Games\Cyberpunk 2077" --mods "D:\MO2\mods" --out "D:\VR-pack-r178"
```

4. Install **CyberpunkVR-Port-Vs-Tweaks-2.50-r178-MO2.zip** at higher priority than the base port. Use a fresh entry and disable older overlays. Keep one active copy of the scripts under `r6/scripts/VRConsume`. Install all the archives and their configuration files together.
5. Start the game through MO2 with an active OpenXR runtime. For rollback disable the overlay and optional patches and restore the prior load order.

The packager reads the game and mod folders. It writes new ZIPs without installing them. It verifies stock hashes when `--mods` is supplied, packs [1,030 item resources](resources.json) including 508 meshes, 359 material instances and 163 textures, and extracts 236 distinct audio sources into 241 checked sound files. It includes the six existing supplemental archives, three liquid archives, the six processed VRConsume recordings, 260 shader overrides, the Flash lock archive and companion WAV, the execution cue, the r176 DLL, input XML, CET and redscript files. The stock check verifies the original [0.2.8.5 files](stock.json) before building. The overlay supplies the compact sight archive, Blade Protocol model, scanner bindings and neural rendering bridge. [runtime.json](runtime.json) pins the distributed files. WolvenKit may generate different archive hashes on separate runs. Compare the extracted resource hashes.

### Rebuild the reflection shaders

The MO2 ZIP already includes the signed shader overrides. To reproduce them, build the `dxil_tool` target from `tools/single_pass_tests` in Release mode and use the Windows SDK version in `tools/hidden_area_tests/ham_shaders.py`. Point the generator at an unmodified 0.2.8.5 installation. It checks the input hashes and writes a new directory. Compare the outputs to `edition/runtime.json` before packaging.

```powershell
py -3 edition/reflections.py "D:\VR-Port-0.2.8.5\cyberpunkvrport\shaders" "D:\SSR-compare" --assembler "build\single-pass-tests\Release\dxil_tool.exe"
py -3 -m unittest discover -s edition -p test_reflections.py
```

## World items and inventory

The [record map](world-records.tsv) covers 169 item records, including both Black Lace variants. The [world selection](world_items.py) uses 155 VR appearances. The 14 entries that keep vanilla world appearances are 80, 90, 93–96, 101, 179, 199–203 and 206. The held models and identifiable vendor purchases still use the interactive catalog. Fresh RealFruit draws can select any of the four fruits.

[The packager](world_items.py) builds item entities and appearances from your installed game 2.50 templates. It reads the original factory table, food template and appearance file, then gives each selected record a private entity. It checks the cooked resource paths and visible components with WolvenKit. Keep ArchiveXL and TweakXL enabled. The map covers objects spawned by item record, the wheel and identifiable vendor purchases. Inventory artwork, decorative scenery and quest props placed directly by mesh remain unchanged. Scene events without an item ID keep their original fallback.

When looking at a supported world item, choose **Eat**, **Drink** or **Consume**. [VRWorldConsume](core/r6/scripts/VRConsume/VRWorldConsume.reds) transfers the stack as usual and requests one physical item. It uses the wheel's hand placement, starting from the dominant hand unless the item has a required side. Selecting the same item in the world keeps an unused copy in hand. Ordinary pickup, unsupported items and play without an active VR reader follow the regular game path.

If equipment occupies the required hand, the port can holster it. The latest request waits up to 12 seconds of simulation time. If it expires or another choice supersedes it, the acquired stock stays in inventory. A failed transfer never triggers a use.

The first successful portion runs the existing full consume action once. Opening, handing over or setting down an item does not spend it. A started item can be picked up and finished after its inventory stack reaches zero. A different unit of the same type has its own unopened state. Empty containers do not grant effects. Equipped neck devices retain the game's charge and cooldown rules.

## Controls

- **Catch and stow** — Pull a consumable toward an empty hand or grip one nearby. Release grip over either shoulder at the pulse to stow an unused item. [Pickup details](PICKUP-149.md)
- **Combat** — Use the lower grip and strike with the head of a hammer. The speed setting scales non-katana damage linearly. [Hammer and hand combat](CONTACT-154.md)
- **Scan** — Hold right trigger while looking around. Flick the left stick horizontally to cycle targets, vertically to select a hack and press X to apply it. Release trigger to resume scanning. [Scanner controls](SCANNER-155.md) · [Camera and vehicle controls](SCANNER-156.md) · [Eye tracking](SCANNER-157.md)

Approach the top, seal or portion with your free hand. One strong pulse marks entry. Each press and release gives its own pulse. Move out and back in to feel the entry cue again.

**Press grip near a carried item with the free hand to take it. Release grip to keep it. Squeeze and release again to set it down.** A wheel selection already counts as a held item. Use trigger for closures, finger foods and taking the syringe. The controls below assume the starting hands. After a transfer, use the opposite hands for those actions. Equipped neck devices use hold-to-carry.

| Action | Controls |
| --- | --- |
| Open a can | Touch the tab with your left hand and press left trigger. The can cracks open once. The hinged tab stays attached. |
| Open a bottle, jar, tube or sealed nozzle | Press and release trigger at the top to take the detached piece. Press the same trigger again and let go to drop it. |
| Hot Roddy’s Road-Ready Coffee | Take the brown cap off the angled metal neck with the opposite trigger. Bring the exposed rim to the mouth for three sips. |
| SOOP and SynthSnack | Tear the tab from the lower right spout with the opposite trigger. Take three sips from the opening. SynthSnack retains its food effect. |
| Wrapped bars | Use the opposite trigger at the right end. Release once to keep the torn foil. Press and release it again to discard the foil. Eat the bar in three bites. |
| Burrito XXL, Rosado and Turquesa | Hold the package in the left hand. Use the right trigger to tear off the end. Press and release again to discard the foil. Pull out the burrito with the right trigger and eat in three bites. You can drop the empty wrapper independently. |
| Shwabshwab | Tear off the strip, then use the right trigger to take each of three termite gummies from the pouch. |
| Sour Planet and Moonchies Original | Tear the left-hand pouch and release the strip as above. Use the right trigger to take the treat. The pouch can now be discarded. The candy shrinks over three licks and leaves a stick. The moonpie takes three bites. |
| Orgiatic Omniflave | Tear the tag on the right. Take three sips from the nozzle. |
| Chips, beans, fish, jerky and other finger foods | Hold the pack on the left. Tear the seal with right trigger, release, then press and release again to discard the strip. Take a portion with right trigger. Bring it to your mouth or use another trigger cycle to set that portion down. You can set the pack down while eating. |
| Sushi | Hold the tray on the left. Point the right hand at an uneaten piece and press right trigger. Eat all six in any order. |
| Bite or sip | Bring the exposed end to the mouth and pull it away between portions. The first accepted bite or sip spends one inventory unit and applies the normal game effects. Later portions only change that physical object. |
| Set down or resume | Squeeze and release grip on a carried item, or use another trigger cycle for a detached lid or portion. Press grip near the resting object to recover it in either free hand. The item retains its opening and remaining portions even when inventory reaches zero. A second copy starts full. It stays available nearby without a timer. Leaving the area by more than 40 m, losing an unused inventory unit or unloading the world can retire it. |
| [Connect to an access point](RELEASE-177.md#wrist-link) | Bring your free right hand to your left wrist. Hold right trigger and guide the plug to the socket. Release once it seats. Let go early to retract the cable. |
| [Load a shard](RELEASE-176.md#physical-shards) | Free both hands. Reach into the left-hand box with your right hand. Press and release right trigger to keep the shard. At either neck port, press and release right trigger again. The port opens its reader for a message or grants the bonus when loading finishes. |
| Remove and drop a shard | Close the reader if open. Reach back to the port and press and release right trigger to pull the shard out. Press and release it again to drop the shard. |
| Box and pickup | Press and release left grip to drop the box. Pick the box back up with left grip or the used shard with right trigger. The first release after pickup keeps it in your hand. |
| Draw or stow a Mantis Blade | Hold trigger on that hand. Flick outward to extend or inward to fold. Use a quick flick before a leap locks. |
| Flash and Thunderclap | Face a visible enemy, including an unaware combatant, within the 2–40 m targeting window. With the perk and a katana or Mantis Blades, hold the weapon trigger for the orange lock, charge sound and pulse. Release to jump, then swing. Turn away to cancel. |
| Climb and mantle | Touch the wall with an extended Mantis Blade, hold grip and pull down. Push or pull to change distance. Pull up toward a clear ledge or launch into reach to mantle. |
| Hybrid blade | Disabled in r170. Equip Mantis Blades directly to use them. |
| [Wall run](RELEASE-178.md#wallrunning) | While airborne alongside a wall, hold grip and trigger together on the wall-side hand. Look along the wall or pull sideways opposite your direction of travel. From a hanging grip, add trigger to run. Release trigger and keep gripping to climb. |
| [Katana execution](RELEASE-175.md#executions) | With Bladerunner rank 3, hold the weapon trigger (right by default) while you slash or stab a marked enemy. The opening hit counts as strike one. You can release the trigger after contact. |
| [Mantis Blade execution](RELEASE-175.md#executions) | With Bladerunner rank 3 and Mantis Blades drawn, face a marked enemy within 3 meters. Release both grips and triggers, then thrust both hands forward together. No contact is required. The first hit comes after the gesture. |
| [Knife execution](RELEASE-175.md#executions) | With Act of Mercy unlocked, hold the weapon trigger and stab a marked enemy. The first stab counts. Pull back between stabs. Throws keep their instant finisher. |
| Execution window | The electronic cue and Berserk visual mark the start. You are invulnerable during the five-second combo. The defaults are half speed and ten hits. Arm cuts can continue the combo. A head hit, the last strike or the timeout finishes the target. Any remaining Sandevistan or Kerenzikov effect continues afterward. |
| Wall jump | Look toward the next wall. Press Jump during the run or up to 0.20 seconds after leaving the wall. Release Jump and press it again in the air for one extra jump. Holding Jump preserves it. Release grip to rearm the next catch. |
| Wall slide | Push one planted hand up deliberately, or hold both blades still on the wall and look down. |
| Ceiling | Plant overhead, then transfer grips. Pull your hands down to move closer, push up to lower yourself and release both grips to drop. |
| Launch | Pull down quickly and release grip. Use both arms and release together for twice the vertical takeoff speed. Push away and release to jump out. Look back during a strong push to backflip if enabled. |
| Block | Hold the off-hand trigger with a sword. With Mantis Blades, cross both blades or raise both hands to your face. |
| Stab and withdraw | Drive a blade point into the target. Pull back to remove it or cut sideways to break the hold. A quick flick cleans a bloody katana. |
| Knife | Tap the weapon trigger to switch grips. Tap again to complete the counterclockwise spin. Hold the other trigger to prepare a throw and release it to return. |
| Neck healing slot | Use a free hand. A weapon, magazine, held object or add-on hand claim blocks the draw on that side. Approach the neck for one pulse. Squeeze grip to draw the equipped device and keep holding. Press trigger with the inhaler at the mouth. For an injector, seat the tip against the body or arm, make a fresh trigger press, then pull back to remove it. The first grip release drops the device. If the pose is unavailable or interaction is blocked, it stows instead. |
| Black Lace, AssKick and Oxy Booster | Bring the nozzle to the mouth and press trigger. Successful use plays the game’s inhaler sound and health monitor effect. Each medication retains its own effect and leaves healing charges alone. Squeeze and release grip to drop the spent device. |
| Health Booster | The case rests on the left palm. Take and discard the cover with two right trigger cycles. Press right trigger at the syringe and release to hold it. You can set down the case. Clear the tip, then touch the body or an arm to inject. Squeeze and release grip to drop the syringe. |
| Capacity Booster, RAM Jolt, Stamina Booster | Take the lid with right trigger and repeat to discard it. Press right trigger again near the pills to take the handful. |
| Ol’ Donkey and RAM Nugs | Tear and discard the strip with two right trigger cycles. Take one pill or three individual nuggets with fresh trigger presses. |
| Jellytricity | Take and discard the cap with two left trigger cycles. Take three sips. |
| Other pill doses | Take both prototype pills or the three other pills together. |
| Pitorro | Hold the handle on the left and bring the right-hand nozzle to your mouth. Press and release right trigger for each of three sips. Squeeze and release left grip to drop the keg and return the nozzle. |

### Hand placement and liquids

The [425 original fit records](poses.json) cover 244 catalog entries, two equipped healing devices, 92 detachable parts and 87 changes to the grip as an item is used. Ten additional [runtime fits](../rust/crates/cvr-ffi/src/mechanics/consume_poses.rs) cover the foil, the Moonchies strip and two pouch grips, the termite pinch both ends of a burrito wrapper, the Hot Roddy’s cap and the SOOP and SynthSnack tabs. The [original dimensions](holds.json) describe the 171 custom designs. A [separate syringe pose](../rust/crates/cvr-rig/src/vrik/grasp/syringe.rs) seats the thumb pad against the plunger with the index and middle fingers under the wings. The fingers follow the stroke. Successful injection cues the health monitor effect.

The [liquid lookup](../rust/crates/cvr-ffi/src/mechanics/consume_pours.rs) covers [131 vessels](fluids.json). For 124 moving fills, each vessel has a measured inner contour with a clearance margin. For each of three nonempty levels the renderer selects one of 50 closed shapes cut at a constant volume. The seven lidded teas and coffees reuse one upright surface. This keeps the fill inside through rotation, at the cost of small steps in surface angle. The same selection runs while the item rests or falls. On 48 models the liquid and outer walls share a mesh component, with the lining and tinted outer glass surrounding the inset liquid. The other 83 use separate volumes. Coffee with Syn-Milk uses a dark brown fill and Latte uses a lighter milk coffee color.

Bolshevik uses clear glass around an opaque amber-brown liquid. Its shell and portrait use smooth normals with no metallic grain. Ab-Synth uses green-tinted glass around brighter green liquid. The glass keeps its tint when empty. Each drink has its own color texture with a uniform value across all mip levels. The same colors apply to the static models and to every moving fill.

In r138, 31 more bottles use smooth translucent liquid without reflections on either face. The five water variants retain 58% opacity and the others retain 83%. Where the glass shared the patterned texture, the interior no longer reflects light and the exterior keeps a softer highlight. The print masks, glass tints and fill geometry are unchanged. The 87 static liquid materials use the same colors as their moving counterparts. Both Abydos bottles retain their opaque shells.

| Material change | Catalog IDs |
| --- | --- |
| Liquid and glass | 64, 65, 68, 69, 70, 102, 105, 106, 108, 109, 151, 152, 154, 155, 156, 157, 195, 196, 209, 210, 211, 212, 213, 216 |
| Liquid only | 63, 67, 78, 79, 103, 104, 207 |

### Drink alignment and texture checks

Each hand has its own finger and contact data for printed food packages, drinks, medication, detached parts and loose portions. Some items use different fits after opening or taking a bite. A change of film thickness moves the contact point without resetting the grip button or rotating the wrist. Pouches present the printed face from the nearest edge. Flat wrappers roll slightly toward you while the other hand can reach the tear end. The kit opens outward and the inhaler outlet stays within reach. Open palms support loose food and pills. Small pieces use a pinch. The syringe thumb follows the plunger while the other fingers retain their grip.

When you take, recover or transfer a drink, the port projects the direction to the mouth onto the plane of the rim. If that direction is unreliable, it uses the wrist. The grip stays fixed as you move, so you can inspect the back label and tilt the item naturally. At pickup, the runtime selects the nearest tested turn about the grip axis in six-degree steps. Cans and round coffee lids permit a full turn. Tags, decorations and asymmetric bottles can limit the available angles. Handles and flexible packages stay in their calibrated orientation relative to the palm.

The printed sleeves align with the opening on all 24 can designs. Matapang and Coffee now have contoured sip lids matching the shape on Decaf. The point used to check a sip follows the opening on cans, lidded cups and the offset neck of Tequila Especial. The stout uses translucent amber glass over an opaque dark brown beer surface. Its motion and volume samples stay the same at each fill level.

The 38 updated drinks use 39 texture resources inside `vr_cellar_r123.archive`. The three liquid archives ship alongside it. If a surface is missing, check that the same release supplies all four archives.

### Opening and bite sounds

An opening plays once, when the tab hinges or the closure separates. Grabbing a portion, dropping the detached piece and picking up the open package are silent. The medical kit hinge is silent too.

| Event | Designs | Audio |
| --- | ---: | --- |
| Tear a bag, wrapper, strip or plastic tag | 42 | [Plastic tear](core/cyberpunkvrport/lua/VRConsume/plastic_tear.wav) |
| Lift a metal crown cap | 5 | [Bottle opening](core/cyberpunkvrport/lua/VRConsume/bottle_open.wav) |
| Remove a screw cap, jar lid, pouch cap, tube cap or medicine cap | 22 | [Cap pop](core/cyberpunkvrport/lua/VRConsume/twist_open.wav) |
| Open a hinged can tab | 24 | [Can crack](core/cyberpunkvrport/lua/VRConsume/can_open.wav) |
| Pull a cork or fitted stopper | 20 | [Stopper](core/cyberpunkvrport/lua/VRConsume/stopper_open.wav) |
| Eat a Devildick Pepper Chip | 1 | [First crunch](core/cyberpunkvrport/lua/VRConsume/chip_crunch.wav) |

The four new recordings are 48 kHz mono PCM. The crunch uses the first bite from 0.730 to 1.390 seconds of the supplied take. Each accepted chip replaces the default eating cue with one crunch. If playback is unavailable, the normal eating cue plays. Phish & Chips contains fish pieces and keeps its normal eating cue.

The pickup and mouth cues use the current hand and model transforms. A press started outside an opening area does not count as a fresh press on entering it. The game can refuse consumption during restricted states.

## Backports

[r139 changes and verification](BACKPORT-030.md) covers the selection from 0.3.0, the 2.50 compatibility boundaries and the room-scale alignment fix.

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

These integrations are separate from the r178 installer. [Build the Aftermath 1.0.1 override](optional/Aftermath%20-%20VR%20Melee%20Patch/README.md)

Pass `--addon "Computer Anywhere - VR Patch"` or another exact key from [addons.json](addons.json). Repeat the option for multiple entries. Use `--addon all` only with all matching inputs. Install each resulting ZIP separately above its prerequisite. The five integrations with file patches require Git and the exact original versions in the MO2 mods directory. When an input differs the tool stops before creating an incompatible overlay.

| Integration | Purpose |
| --- | --- |
| DigitalVixen Core | Body targeting, hit response and deflection integration. |
| Neuralware – Chipware Expansion | A counted draw restores neural capacity on a cooldown. |
| Neuralware – Sandevistan Duration Fix | Extend an active effect in proportion to charge gained. |
| Enhanced Kerenzikov | Hold left stick click to end the effect. The default is 0.7 seconds. |
| Takedowns | Adapt prompt input. |
| Trauma Team International – Premium Coverage | Fit rescue videos to the VR view. |
| Preem Weaponsmith 2.0 | Align the picker window. |
| Tutorial Popups | Adapt tutorial display in VR. |
| Drug Dealer | Correct pages and notification scale, and stabilize world markers with Objective’s HUD. |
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

The [Rust handler](../rust/crates/cvr-ffi/src/mechanics/consume.rs), [model lookup](../rust/crates/cvr-ffi/src/mechanics/consume_data.rs), [host geometry](../rust/crates/cvr-host/src/consume.rs) and [script bridge](core/r6/scripts/VRConsume/VRConsume.reds) work together. The base release supplies the remaining SDK and engine components. Follow the upstream [build instructions](../CONTRIBUTING.md) with the 0.2.8.5 submodules and Windows x64 toolchain if rebuilding the plugin. This release used Rust 1.93.0 with the 2.50 branch dependencies. Build the Release target `cyberpunkvrport_stereo`, then pass the result via `--dll`. Keep the checked-in runtime intact while validating a local build.

```powershell
py -3 -B edition/tests/beverages.py
py -3 -B edition/tests/exercise.py
py -3 -B edition/tests/digits.py
cargo test --locked --manifest-path rust/Cargo.toml -p cvr-host -p cvr-input -p cvr-rig
```

Blender checked all 150 Trailerbrew grain and liquid combinations against the glass. The grain and beer components share one orientation decision at each of three fill levels. The [private surface builder](held_surfaces.py) prepares 53 held props from installed assets. It preserves original game paths and creates a separate archive for the hand renderer. The custom catalog uses cooked mesh backs for opaque films and printed surfaces. Transparent shells retain their original wall geometry.

For r148 we checked 38 exported meshes and 29 texture maps, including the open and sealed geometry of all 24 cans. The viewer tests covered 320 stage and grip combinations. Lighting, transparency and grip comfort still need headset testing.

The r138 audit checked all 1,707 resources and compared the 4,650 bottle fill meshes with the offline viewer. All 77 simulated interaction tests passed. Test the bottles in the headset under bright and dark lighting to assess the final glass rendering.

For r137, the archive audit checked all 1,707 resources and 218 external references. All 300 liquid meshes for these two bottles matched the geometry in the offline viewer. The 77 simulated interaction tests passed. Check transparency and highlights under in-game lighting in both eyes.

r136 passed 77 interaction tests, 33 host tests, 47 input tests and 21 rig tests. The alignment test checks 72 fitted vessels in both hands at four stages and 24 angles. The new tests check both hands and all 171 designs for stable transforms, including missing tracking data. The separate local viewer uses a fixed reference palm with the game’s fitted finger rotations. The offline mesh check found no triangle crossings in 1,762 hand and stage combinations in the local viewer, plus 176 additional game grip checks. A separate sweep checked 12 pickup directions for both hands on all 171 designs. The reference rig and item geometry used to calculate these poses stay local. The runtime includes the fitted data. The previous archive audit checked all 1,705 resources and 218 external references on the test profile, including all 163 texture files, 445 material instances and 940 meshes. The earlier r128 hand review used rendered geometry on a captured first-person rig for both hands. Blender checked 18,600 moving fill and orientation combinations against the vessel walls after a WolvenKit round trip. Automated interaction tests also checked 1,050 lidded cases for a stable surface. New grips still need a hands-on VR check. The Windows build retained 2,999 exports, 759 imports, 568 native names and 62 embedded shaders. The legacy checks use updated text for two anonymized settings and two changed drop messages and the vendor selection and drink alignment messages. A live headset test remains necessary for controller reach, tracking, glass compositing, haptic strength and grip comfort.

### Headset smoke test

Check NiCola, ChroManticore Lime, Coffee and 21st Stout in hand, after dropping and after recovery with the other hand. Check the drinking direction and inspect the reverse label by rotating your wrist. Compare a world Drink choice with a wheel draw. Use ordinary pickup on a second item. Try Hot Roddy’s, SOOP and SynthSnack while sealed, then open each and test the exposed rim, the back of the pouch and the pause between sips. With Black Lace, AssKick and Oxy Booster, check that one accepted trigger press gives the inhaler sound and the health monitor effect.

With a capped bottle, check the approach pulse. Press and release trigger to keep the cap, then repeat to drop it. Swap the bottle to the free hand with grip. Start with one bottle and check for zero inventory after one sip. Set it down, recover it with the other hand and finish without another inventory charge. Repeat with a second unopened unit, six sushi pieces and a vendor purchase. Check a dropped game item, a shared bottle record and a medkit on the ground. Rotate both Vatnajökulls, Coffee with Syn-Milk and Latte through a full turn before and after each sip. Check that glass shows in front of the fill. Use trigger to take the kit syringe, check the plunger and verify that only tip contact activates healing. Try both neck devices, four opening sounds, six sushi pieces, a loose bite with the tray set down and three keg sips. Verify wheel selection, movement and scene transitions.
