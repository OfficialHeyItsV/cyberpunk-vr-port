# CyberpunkVR Port - V's Tweaks

**[Download r178 for MO2](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r178/CyberpunkVR-Port-Vs-Tweaks-2.50-r178-MO2.zip)** · [Install](edition/INSTALL.md) · [Controls](edition/README.md#controls) · [Release notes](edition/RELEASE-178.md) · [Release and checksum](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r178)

This community fork runs on **Cyberpunk 2077 PC 2.50** with the [original VR port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) and an OpenXR headset. Install the base port first, then give this patch higher priority in MO2. Keep just one version enabled and back up your saves.

[For players](#for-players) · [For developers](#for-developers)

## For players

### Move, drive and look around

- Lean around corners, crouch and reach with your own hands. Your body follows your head and realigns when a finisher or story animation gives you control again.
- Grab the steering wheel or bike handlebars. Lean into turns on a bike or shoot from a car.
- Choose smooth or snap turning, reposition the display in your headset and adjust settings in VR. You can turn frame generation on or off.

### Shoot, reload and fight up close

- Raise a gun to see the sight's own aiming mark without squeezing the aim trigger. Brace it with your other hand, change magazines and rack the slide. Sniper scopes have a separate zoomed view.
- Swing a katana, punch with Gorilla Arms, lash out with Monowire or bring down a hammer head first. Swing speed affects impact. You can stab, pull the blade free and strike again.
- Switch knife grips with the weapon trigger. Use the other trigger to spin into a throw. Block with a sword by holding the other trigger, or cross your Mantis Blades to guard.
- Watch blades heat up, flick off blood or cool a hot blade in water. Heat and blood stay on a sheathed katana and fade over time. Errata keeps its own flame effect.

### Climb and leap with Mantis Blades

- Equip Mantis Blades. Hold the trigger and flick that hand outward to extend a blade, inward to fold it. Plant a blade and hold grip to climb. Pull with both arms and let go for a stronger launch.
- Move across ceilings, pull over ledges or slide down a wall. To wallrun, jump alongside a wall and hold grip and trigger together on the wall-side hand with a Mantis Blade out. You can also add trigger while hanging. Look where you want to go and press Jump to kick off. Release Jump and press again for an air jump.
- With **Flash and Thunderclap** unlocked, face a visible enemy with a katana or Mantis Blades drawn. Hold the weapon trigger for the orange lock, sound and pulse. Release to leap, then swing.

### Finish a marked enemy

| Weapon | Required perk | How to start |
| --- | --- | --- |
| Katana | Bladerunner rank 3 | Hold the weapon trigger and land a slash or stab. |
| Knife | Act of Mercy | Hold the weapon trigger and stab. Pull back between hits. |
| Mantis Blades | Bladerunner rank 3 | Within three meters, release both triggers and grips. Thrust both hands forward together. You don't have to hit first. |

Listen for the electronic cue and watch for the Berserk effect. By default you get **five seconds of protection and up to ten hits at half speed**. A head hit ends it early. The last hit or the timer finishes the target. A slower active implant can keep time below half speed. Any time left on Sandevistan or Kerenzikov carries over.

### Hack, read shards and use the menus

- **Wrist cable** · Hold right trigger at your left wrist and bring the plug to the access point. Release when it seats. Let go early to reel it back in. In r177 the plug lines up with the socket even when you turn your head.
- **Quickhacks** · Hold right trigger to lock a scan. Flick the left stick sideways to change targets, up or down to pick a hack, then press X. Scan on foot, through cameras or from a vehicle. Supported headsets can use eye tracking.
- **Shards** · Take a chip from the case in your left hand with right trigger. Press and release again at your neck to read a message or collect a reward. Reach back to remove the chip.
- **Menus** · Point at the weapon wheel, browse inventory, check the map and use the phone in VR.

### Eat, drink and heal

- Pull a snack into your hand, choose it from the wheel or select **Eat**, **Drink** or **Consume** in the world. Release an unused item over either shoulder when you feel the pulse to put it away.
- Pop a can, remove a stopper, tear a wrapper or take sushi from a tray. Tilt a glass to see the liquid move. The first bite or sip spends one item. Set it down and pick it back up to finish it.
- Use a free hand to grip your equipped healing item at your neck. Press trigger with the inhaler at your mouth. With an injector, plant the tip against your body, press trigger to administer and pull it free.

[All 171 item designs](edition/CATALOG.md) · [Hand controls and settings](edition/README.md#controls)

## For developers

This branch keeps the **2.50** game interface and **0.2.8.5** loader. It incorporates [selected upstream changes](edition/README.md#backports) and the fork's gameplay features. The [feature register](edition/FEATURES.md) records their history. The controls above reflect the current defaults.

### Runtime and source map

| Area | Implementation |
| --- | --- |
| Tracking and rendering | [OpenXR](rust/crates/cvr-xr), [camera](rust/crates/cvr-camera), [render policy](rust/crates/cvr-render) and [D3D12 helpers](rust/crates/cvr-gpu) cover tracking, eye transforms, stereo passes and GPU resources. [Room-scale motion](rust/crates/cvr-body/src/roomscale.rs) updates the body baseline after long frames. |
| Hands and firearms | [Physics hands](rust/crates/cvr-physhands), [optics](rust/crates/cvr-ffi/src/mechanics/optics.rs) and [reloads](rust/crates/cvr-ffi/src/mechanics/reload.rs) handle contact, sight selection and magazine state. |
| Melee and traversal | [Melee](rust/crates/cvr-ffi/src/mechanics/melee.rs) handles strike detection. [Blade Protocol](rust/crates/cvr-ffi/src/mechanics/blade_protocol) handles wall movement, parries, effects and finisher state. Trigger-held katana and knife contacts count as the first hit. The paired gesture is exclusive to Mantis Blades. Hybrid deployment is disabled. |
| Scanner and wrist link | [Scanner selection](rust/crates/cvr-ffi/src/mechanics/scanner_gaze.rs) keeps the target ID aligned with the HUD and supports head-directed fallback. [VRLink](edition/core/bin/x64/plugins/cyber_engine_tweaks/mods/VRLink/link) resolves socket transforms and hand input. [Redscript](edition/core/r6/scripts/VRLink/vrport_link.reds) checks device eligibility and starts the game's personal link. |
| Shards | [VRShardBox](edition/core/bin/x64/plugins/cyber_engine_tweaks/mods/VRShardBox) manages case and chip handling. [Shard state](rust/crates/cvr-ffi/src/mechanics/data_shard.rs) and the [VR reader](rust/crates/cvr-ffi/src/mechanics/menu_shard.rs) coordinate insertion, rewards and messages. |
| Consumables | [World records](edition/world-records.tsv) cover 169 records, including 155 VR world appearances. [Consumption](rust/crates/cvr-ffi/src/mechanics/consume.rs) tracks portions and inventory use. [Liquid selection](rust/crates/cvr-ffi/src/mechanics/consume_pours.rs) switches the visible fill geometry while the container and label stay fixed. |

### Build and verify

- [Build the native plugin](edition/INSTALL.md#rebuild-the-native-plugin) or [rebuild the public ZIP](edition/INSTALL.md#build-the-public-zip-from-source). The [packager](edition/package.py) checks distributed files against the [runtime manifest](edition/runtime.json).
- Run the [development checks](edition/README.md#development-and-checks). The [wrist regression test](tools/hand_tests/wrist_link.lua) runs from the repository root with Lua. [r178 validation](edition/RELEASE-178.md#validation) separates simulated game tests from physical headset checks.
- See the [source layout](CONTRIBUTING.md), [change history](edition/HISTORY.md), [edition credits](edition/CREDITS.md) and [original port guide and credits](UPSTREAM-README.md). Use the installation instructions at the top of this page for this fork.
