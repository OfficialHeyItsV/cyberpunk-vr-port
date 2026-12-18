# Cyberpunk VR 2.50 · Beta Patch r158

For **Cyberpunk 2077 PC 2.50** and [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). This is an unofficial 2.50 backport. Keep your existing loader.

## Installation

1. Back up your MO2 profile. Close the game and disable the older Beta Patch.
2. Install **CyberpunkVR-2.50-r158-MO2.zip** as a new mod. Enable it and give it priority over 0.2.8.5. Keep one copy of the VRConsume scripts.
3. If you use **Clear Screens 1.1.1**, install **Clear-Screens-VR-Sights-Compatibility-r158.zip** separately in your VR profile. Let it win the conflict with Clear Screens. This disables the exposure mask that obscured reticles. Other screen meshes and scripts stay active. Some displays may look brighter. Disable the separate patch to restore the mask.

[Requirements and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r158/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r158/edition/README.md) · [Changes through r157](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r158/edition/RELEASE-157.md)

## What changed since r157

**Aiming**

- Line up a non-sniper sight to use its own aiming mark. Moving off the sight restores the normal hip-fire laser behavior. The existing sniper scope path remains in place.
- Smaller aiming marks leave more of the target visible. Short 01, 02, 03 and 04 now use 50%, 43%, 42% and 38% of their previous widget scales. Long 02 uses 44% for the center dot. Its outer ring and lower marks keep their size.
- The optional [Clear Screens fix](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r158/edition/compatibility/clear-screens/README.md) is distributed separately.

**Mantis Blades and healing**

- Hold the trigger for one arm, then flick the wrist to deploy or retract its blade. You can use an off-hand blade while carrying a gun or katana.
- Integrated Inturio’s Blade Protocol 1.5.1, including parries, crossed guards, deflection, traversal and blade effects. The local contact routines use the same arm calibration, reach and guard settings.
- Each arm keeps its own contact and piercing history. Folding a blade clears the previous sweep. Improved delivery of confirmed off-hand strikes against the contacted character.
- Use a free hand for the neck draw. Keep holding grip to carry the device. Use the inhaler at your mouth. For the injector, seat the tip, press trigger to administer and pull it back out. Release grip to drop it.
- A weapon or a held prop blocks healing in that hand. The neck and left-shoulder gestures also respect the hand used for a shard or link plug. A free palm can still draw a heal with arm cyberware equipped. Only one device can be active.

**Scanner and vehicles**

- Trigger lock remains the default and its setting is back in the VR menu. With lock active, use the left stick to navigate. Each deflection steps once.
- With lock and trigger tagging disabled, the right stick now moves directly through the quickhack list on foot and through security cameras. Return it to center between steps. Click the right stick to tag, press Y to change tabs and X to upload.
- Fixed scanner selection of your own remotely controlled vehicle. Kept gaze fallback, camera target selection, seat controls and the safeguards against exiting a vehicle while applying a hack.

**Other changes**

The [0.3.1 integration](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.1) includes physical perk support, a 3D shard reader, door controls, vehicle handling, body alignment, inventory and controller updates. The [0.3.1.5 fix](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.1.5) addresses a crash in the Foveated and Advanced settings tooltips.

## Compatibility and verification

This release keeps the verified 2.50 addresses. It omits the 2.51 streaming allocation and world UI atlas changes, the camera aim-assist hook, the new smart-targeting hook and incompatible lighting and ray-tracing passes. The public installer includes the neural rendering bridge. The optional NVIDIA runtime can be added locally using the build instructions.

The native plugin preserves all 3,017 previous export names. We ran 1,291 component tests, including an input XML comparison against the legacy C++ merger. The 152 separate edition tests cover consumables, pickups, impacts, swipe detection, syringe joints and item resources. We compared the contents of the repacked archives after extraction.

The game tests use simulated OpenXR controllers and head poses. The suite and save fixtures stay outside the mod. The sight tests measure alignment with the simulated eye. They do not measure projectile impact at range. Physical headset comfort, real controller vibration, hardware eye tracking and driver-specific rendering still need hardware checks. We have not played every quest or tested every possible mod combination.

## SHA-256

| File | Digest |
| --- | --- |
| CyberpunkVR-2.50-r158-MO2.zip | `83967850b1d518b95bc657ac9cbab01850731cc5525d78adfd8d546f47f36fec` |
| Clear-Screens-VR-Sights-Compatibility-r158.zip | `85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d` |
