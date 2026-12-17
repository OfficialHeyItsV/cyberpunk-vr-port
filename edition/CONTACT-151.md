# Katana contact and weapon selection · r151

This local build for Cyberpunk 2077 2.50 includes [the r150 injector and pickup controls](INJECTOR-150.md).

## In play

- Fast katana cuts can connect from near the guard through the tip. You can cut back through a target as you reverse your hand. A blade bouncing against an enemy should only deal damage once on that pass.
- Hold Y and point at a weapon with the controller. The wheel uses the tracked controller even when the weapon has a custom grip angle.
- The Pitorro can be stowed over either shoulder before the first sip.
- The three permanent upgrade foods stay in inventory for physical use when the VR interaction system is running. Taking the dose spends one item and applies the game's bonus.
- Physically crouching and standing up again should change V's stance with you.

## Implementation

A katana uses its authored tip when an early attachment measurement is short. Each sweep checks for obstructions at multiple points along the blade. A secondary lookup can find a character when the motion starts inside the collision volume. The target still needs a matching hit shape on the actual swept blade. The sweep allows 38 mm of radial tolerance for a katana. A lookup can start farther back to find a candidate, but the blade length and the damage check stay tied to the physical segment. Repeated contact shares a claim across adjacent body parts. Controller motion distinguishes a returning cut from a visual rebound.

The wheel reads the live view and tracked hand first. Its rig fallback uses the calibrated wrist rotation. The crouch bridge resolves the status effect overload by its argument types. The inventory change only intercepts the game's nested automatic consumption call for the three permanent foods while a VR reader is active. Manual use still reaches the game.

## Validation and remaining limits

In the isolated game with simulated OpenXR controllers, both frame generation settings completed all 169 consumable records. The wheel selected the requested weapon on all 21 changes. Both main katana runs registered all 44 strikes and rejected eight deliberate misses each.

Including additional rapid follow-ups, 180 of 184 intended strikes connected. In four high cuts the spatial query found a character and the swept blade found no intersecting body part. The target's torso recoiled even when its root stayed in place. The low-cut control registered all 32 attempts. A missed body-part contact remains possible. The slow trials used global time dilation at 22% speed.

The game process also gained about two Windows handles per second in both long lab runs. The owner remains unresolved. The test suite stays separate from the installed mod.

## Checks for a headset

1. Cut at a moving enemy and reverse quickly. Try a wrist cut, a thrust and a deliberate miss. Repeat with Sandevistan and Kerenzikov.
2. Change cyberware at a ripperdoc. Hold Y with the katana equipped and choose each gun. Check the pointer and laser against your actual hand angle.
3. Stow a fresh Pitorro over each shoulder. Take a sip, set it down and pick it back up. Check for one brief vibration on approach.
4. Crouch in a safe space, then stand. V should enter and leave the crouch state without remaining stuck.
