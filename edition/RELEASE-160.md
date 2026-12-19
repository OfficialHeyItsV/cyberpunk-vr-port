# Cyberpunk VR 2.50 · Beta Patch r160

**[Download the r160 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r160/CyberpunkVR-2.50-r160-MO2.zip)** · [Installation and source build](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r160/edition/INSTALL.md) · [All controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r160/edition/README.md#controls) · [Compare r159 and r160](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/compare/cp2077-2.50-r159...cp2077-2.50-r160)

For **Cyberpunk 2077 PC 2.50** with [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) and its loader. This unofficial update adds a visible leap lock, directional blade gestures and ceiling traversal. It also improves wall runs, slides, sight visibility and body alignment.

## How to wallrun

1. Extend a Mantis Blade. Jump beside a steep wall or pull yourself up until both feet are clear.
2. Touch the wall with **one blade tip** and hold **grip** on that controller. Leave the other blade free.
3. Pull the planted hand sharply **along the wall, opposite your intended travel**. Facing the wall, pull left to run right. Try a quick horizontal stroke of about 12–15 cm in a tenth of a second. Keep holding grip.
4. Release grip to let go or plant the second blade to switch back to climbing. A run lasts up to 2.1 seconds. Pause your hand briefly before release for a straight drop.

You can also jump while running parallel to the wall and catch it with one blade. With enough sideways momentum, the run starts on contact. If you only cling, check that your feet are off the ground and that the pull is mostly sideways. The trigger controls the blade and the leap. Grip controls wall contact.

## What changed since r159

### Mantis Blades and Flash and Thunderclap

- **Draw or stow each blade.** Hold that hand’s trigger and flick outward to extend or inward to fold. Repeating the same direction leaves the blade in its current state. This also works with a free-arm blade while holding another weapon.
- **New folding animation.** The cover lifts, the blade swings out and the sections extend. Stowing reverses the sequence. The joints keep their proportions throughout the motion to prevent the forearm mesh stretching.
- **Lock a leap.** With Flash and Thunderclap available and a katana or Mantis Blades drawn, face a visible hostile about 3–4 metres away. Hold the weapon trigger steady for a gold chest marker and one haptic pulse. Release to lunge, then swing to strike.
- **One press, one action.** A quick inward flick before lock stows the blade and cancels the leap. Once locked, moving that wrist inward leaves the blade out. Turning away or losing the enemy cancels the lock. Release and press again to acquire a new target.

### Climbing and movement

- **Cross ceilings.** From a wall, plant the free blade in the underside above you before releasing the wall hand. Alternate grips and pull sideways. The overhead hold keeps you on the overhead plane and prevents wall runs, slides, mantles, jumps and backflips from starting there.
- **More reliable wall runs.** The game reads the sideways pull over several controller samples. Catching a wall during a running jump can carry your momentum into the run.
- **More deliberate slides.** Push a planted hand upward to descend, or hold both grips still and look down. Small wrist corrections and repeated tracking frames are less likely to start a slide.

### Sights and body alignment

- **Attachment reticles** light when you equip a sight, swap it or redraw the weapon. You can bring the weapon to eye level with the left trigger released. The change leaves zoom, spread and the player’s aim state alone.
- **Head and body alignment** recovers during rapid movement, scripted sequences and finishers. In strict body alignment mode, V stays under the rendered head even when the movement system skips an update. Crouching, bending and relative joint animation remain active.

## Install or upgrade

1. Back up your profile and close the game. Keep the 0.2.8.5 base port and matching loader.
2. Disable the previous Beta Patch. Install **CyberpunkVR-2.50-r160-MO2.zip** as a fresh mod and give it priority over the base port. Keep one active copy of the VRConsume scripts.
3. **Clear Screens 1.1.1 users only** can install the [optional VR Sights Compatibility ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r160/Clear-Screens-VR-Sights-Compatibility-r160.zip) separately. It must win conflicts with Clear Screens. The r159 compatibility files are unchanged, so existing users can keep them.

## Technical changes

- Blade gestures project motion onto the headset’s lateral axis in tracking space. Invalid samples reset gesture history. The two-pivot animation preserves bone scale and link lengths. Deployment takes 340 ms and retraction takes 360 ms.
- The VR lock uses the native charged melee state, visible hostiles, a cover check and a 2–5 m acquisition window. An 8° acquisition cone widens to 14° after lock. The leap decision and entry hooks resolve the same entity ID while the native state machine retains perk and movement checks. The `melee_leap` diagnostic reports lock state, charge, cancellation and leap distance.
- Wall runs use displacement parallel to the wall. A stroke needs at least 7.1 cm of lateral travel and 1.08 m/s of lateral speed. A run moves at 5.8 m/s and has a 0.55-second cooldown. A running catch accepts 2.25–10 m/s along the wall. The solver prioritizes the ceiling plane during handoffs. Slide detection checks sustained upward travel across multiple poses.
- The optics hooks read the active VR session flag and reinitialize the attachment’s aim widget when needed. The rig checks movement deltas separately from the current eye target and applies the final horizontal correction after animation blending. `body_height` now reports horizontal eye error.
- Only `cyberpunkvrport/cyberpunkvrport.dll` changed among the 549 files in the main ZIP. The repository includes the matching Rust source, bundled DLL, runtime hash, packaging script and updated controls.

## Verification and limits

Cyberpunk 2077 2.50 ran in an isolated MO2 profile with simulated OpenXR head and controller input at 108 Hz, with frame generation on and off. Both runs covered the Mantis and katana leap controls, blade gestures, wall runs, slides, wall-to-ceiling transfers, ledges, jumps, flips, dives and a Bladerunner finisher. Maximum sampled blade-tip drift was 1.1 mm. All 1,485 component checks passed.

All 12 tested attachments showed their reticles on an Ajax with neutral triggers. The yellow Add-Vantage and Long 05 also retained their marks through a left-trigger press and release. The original trigger-only symptom did not reproduce on that rifle. Other weapon combinations and physical headset comfort still need player feedback.

A 12-hour in-game menu skip showed no sustained pacing drop in either simulator run. These tests bypass headset streaming. This release makes no change to frame pacing or streaming settings.

## SHA-256

| Download | SHA-256 |
| --- | --- |
| CyberpunkVR-2.50-r160-MO2.zip | `b102ee6254c414cef5ea91dce3a385be60cb32d17037658f301c60f6a6cc63d5` |
| Clear-Screens-VR-Sights-Compatibility-r160.zip | `85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d` |
