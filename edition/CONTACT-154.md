# Hammers and hand combat in r154

This private update for Cyberpunk 2077 2.50 builds on [r153](CONTACT-153.md).

## Hammers

The standard hammer and Sasquatch’s hammer now sit in the lower hand wrap. The wrist moved 47.7 cm along the handle and rests 11.4 cm from the butt. The stock two-hand holds move the support hand up the shaft. The original controller calibration and finger rotations are preserved.

Both player meshes have the same geometry. Their steel heads span 26.2 cm between faces, measure 15.6 cm across and stand 14.1 cm tall. The old generic 35 cm damage line stopped before the head. Five boxes now describe physical contact with the shaft, collar and head. Nine overlapping rounded segments cover the head for damage. The handle can contact scenery. Hitting with the handle alone does no damage.

Rapid turns subdivide the swept head around the lower grip. Controller movement and wrist rotation determine when a new stroke begins. The rendered head determines what it hits. The weapon class shares these dimensions, so custom meshes with different proportions may need different measurements.

## Other melee changes

- Either bare fist can land a hit. Each hand gets its own impact pulse, including when both hands hit together.
- Pulling a punch or a thrust back toward the body ends the attack. A sideways return cut or another forward punch can hit again.
- A Mantis Blade or Monowire strike can cross several parts of one enemy without dealing multiple hits. Each hand can still strike another enemy during the same swing.
- Fast return cuts with Monowire can hit even when the wire never fully leaves the target. Holding the controller still cannot start another attack.
- A small movement of the knife or machete model as the arm settles no longer counts as a second cut.

## Damage and recoil

With **Damage follows swing speed** enabled, hammers and other non-katana melee weapons now use swing speed divided by the full-damage speed. With the default 5 m/s setting, a 5 m/s strike gives 1× damage, 10 m/s gives 2× and 15 m/s gives 3×. Gorilla Arms retain their lower full-damage speed of 3.33 m/s. The existing input ceiling is 30 m/s. The katana retains its prior curve. Combo, two-hand bonuses, armor, perks and enemy defenses can all change final health loss.

The force calculation uses tracked speed, weapon weight and the existing two-hand bonus. The initial recoil speed of the struck body part increases in proportion to force. At the joint travel limit the motion starts more quickly. The return time stays the same. The existing ragdoll impulse remains proportional to force, subject to the game's physics and the push strength setting.

## Contact detection

The two arm histories use tracking time. Each stroke requires physical controller translation or rotation and is checked against solved geometry. The per-hand target list survives a brief loss of contact. Retraction suppresses new impact checks before the avatar catches up. The collision test samples separate points along the arm weapon, then checks the selected hostile NPC's hit shapes. A small allowance for the knuckles, blade thickness or wire is used only if the center line misses. A ray hitting the player cannot hide another point with its own clear line of contact.

The native delivery box for a club includes a small margin at the verified point of contact. Target selection still requires the original sweep to intersect that NPC. A new strike on the same person requires a new physical stroke. The blade damage filter compares the native hit with the swept surface for regular slashes. It keeps the existing tests for punctures and follow-throughs.

## Validation

The stand-alone lab runs Cyberpunk 2077 in stereo with simulated OpenXR input. It logs simulated controller acknowledgements, native attacks, damage before and after scaling, health changes, recoil, hit confirmations and haptic output. The tests activate the equipped Sandevistan and Kerenzikov and check time dilation on hit. Paired sessions check the port's frame generation setting and both eyes' frame generation activity. A separate session checks left-handed controls.

Controlled trials use a temporary NPC with movement and wound reactions restricted. Free-target checks run separately. Some repeated combinations use extra target health. The lab, its test NPCs and the save guard are separate from the install.

Run `py -3 edition/tests/swipes.py` with Rust available to replay the hammer geometry, blade, scaling and recoil checks. Hardware tracking, physical controller feel and the subjective strength of the reactions still need headset review.

### Results on the installed DLL

- The hammer suite covered both stock variants, both frame generation settings and left-handed mode. Across 76 trials, 112 connecting strikes each produced one confirmed hit. Twelve handle-only and out-of-reach passes produced none.
- All 297 planned arm scenarios had a matching run, including 20 negative controls. The log also retains 19 interrupted trials and three short results. Two alternating Mantis Blade bursts had tracking gaps. One simultaneous Gorilla Arms strike hit only on the right. The repeats matched on both sides.
- The separate held-weapon suite included the hammer trials. 168 of 169 trials matched. One Tanto swing reached the target’s broad collider without crossing an anatomical hit shape. Five repeats, including two at closer range, connected.
- The offline test runs passed 58 checks. These results cover the recorded inputs and finite timing cases. They cannot establish that every possible swing registers.

## Headset checks

- Equip each hammer. Check the lower grip, then take the upper handle with the other hand. Release the support hand and check the primary grip again.
- Strike a target at the end of your reach using each face. Try a downward strike, an upward return and a short wrist turn. A handle-only pass should do no damage.
- Repeat four quick alternating blows against a durable target at normal speed and with each implant active. Repeat with frame generation toggled. Expect one impact per connecting stroke.
- Compare a slow strike with a faster one using the same weapon, no combo and the same target area. Check impact feedback and direction of the recoil.
