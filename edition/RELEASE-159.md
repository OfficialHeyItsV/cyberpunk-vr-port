# Cyberpunk VR 2.50 · Beta Patch r159

For **Cyberpunk 2077 PC 2.50** and [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). This is an unofficial 2.50 backport. Keep your existing loader.

## Installation

1. Back up your MO2 profile. Close the game and disable the older Beta Patch.
2. Install **CyberpunkVR-2.50-r159-MO2.zip** as a new mod. Enable it and give it priority over 0.2.8.5. Keep one copy of the VRConsume scripts.
3. If you use **Clear Screens 1.1.1**, install **Clear-Screens-VR-Sights-Compatibility-r159.zip** separately in your VR profile. Let it win the conflict with Clear Screens. This disables the exposure mask that obscured reticles. Other screen meshes and scripts stay active. Some displays may look brighter. Disable the separate patch to restore the mask.

[Requirements and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r159/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r159/edition/README.md) · [Changes through r158](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r159/edition/RELEASE-158.md)

## Mantis Blades

- **Plant and climb.** Extend a blade, bring its tip against a steep wall and squeeze grip. Pull down, reach with your other blade, grip again and release the first hand. A bent elbow no longer lets your own body hide the wall from the blade.
- **Hold a steady position.** The wrist keeps its roll as the blade angles into the wall. The blade pivots and extends to stay planted as you move. A folded blade releases its hold. After a brief stall the game checks that the tracked hand is still in reach, the blade is open, the grip is held and the wall is still there.
- **Climb onto a roof.** Pull up near a clear ledge. V rises above the lip before moving onto the landing.
- **Run or slide.** Pull sharply sideways on one planted blade while airborne to run along the wall. Hold both grips and look down to slide. The slide respects your speed setting, and the blade tips move with you. A floor check stops the slide at the bottom.
- **Jump or flip.** Push away and release grip. For an optional backflip, look away from the wall and use a stronger push. Pause before letting go for a regular drop. The game remembers the push briefly when the last controller movement and grip release arrive on different frames.
- **Dive.** While airborne, look down, hold grip and thrust that blade down. A movement from the opposite hand cannot trigger the dive. A dive that times out well short of its target no longer deals a remote impact.

## Technical changes

A vehicle strike now checks the vehicle collision group if the initial ray misses or strikes V. The port reads wheel positions from the rendered wheel meshes.

The traversal solver uses the rendered tip of each native blade and checks static collision when a contact ray starts inside V. It consults the player state machine's ground flag when the locomotion state omits an airborne transition. New checks cover climb reach, release timing, ledge clearance and interrupted tracking.

Only the native plugin changes in the main ZIP relative to r158. The Clear Screens compatibility archive stays separate. The WARP regression test now verifies heap creation and eviction counters because a new allocation can reuse a freed pointer address.

## Verification

The r159 test cycle ran Cyberpunk 2077 2.50 with simulated OpenXR controllers and head poses, with frame generation off and on. It covered hand-over-hand climbs, both ledge catches, slides, wall runs, jumps, backflips, aerial dives, retraction and blade effects. The effects tests seeded heat and blood before checking cooling, drips and wrist cleaning.

Regression checks covered the off-hand blade with a pistol and katana, fast katana strikes at normal speed and under time dilation, combat guards, the weapon wheel, occupied-hand healing and 3D shards. The game confirmed the struck front and rear wheels on a disposable Archer Hella. The separate test tool stays outside the mod.

All 1,480 component checks passed, including the local input and game address checks. During a disk stall, the test system lost tracking and missed a flick. The release tests ran separately from compilation and packaging.

Physical comfort, real haptic strength, every perk combination, water quenching, corpse interactions and a working door panel still need manual play. The door and perk logic passed component checks. The test scene had no usable door panel.

## SHA-256

| File | Digest |
| --- | --- |
| CyberpunkVR-2.50-r159-MO2.zip | `4404e748215cdbf6d21cb6f26467d000d09d6fcaf4d5b139befc6292bb93c4bb` |
| Clear-Screens-VR-Sights-Compatibility-r159.zip | `85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d` |
