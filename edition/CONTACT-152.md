# Katana returns · r152

This local build targets Cyberpunk 2077 2.50 and includes [the r151 fixes](CONTACT-151.md).

## What changed

Fast cuts sometimes ended at the controller just before the katana model moved. The port can now match that delayed blade segment to the preceding tracked grip movement or wrist turn. It checks the direction and accounts for movement already used.

A quick backhand can also cover much of its path in one game update. The old tracking filter could mistake that for a jump, clear the swing and mute the next 50 milliseconds. The katana now checks for a recent movement along the same path, including a reversal after an outward swing. If a fast cut begins from rest, the next distinct tracking sample can confirm it by continuing along that path. A repeated frame, tracking loss, a change of tracking space or a snap back cannot provide that confirmation.

A native body hit is still required. Reach, the damage formula, armor checks, stab and lodge rules, recoil and ragdoll behavior are unchanged.

## Verification

The separate lab ran Cyberpunk through MO2 with simulated OpenXR controller inputs. Slow motion used the game's global time dilation at 22% speed. The lab checked the loaded DLL, frame generation activity, controller paths, accepted body hits, damage confirmations and target health.

| Frame generation | Game speed | Hits on the controlled target | Hits with normal wound reactions | Damage on deliberate misses |
| --- | --- | --- | --- | --- |
| Off | Normal | 31/31 | 17/17 | 0/4 |
| Off | 22% | 31/31 | 17/17 | 0/4 |
| On | Normal | 31/31 | 17/17 | 0/4 |
| On | 22% | 31/31 | 17/17 | 0/4 |

The controlled target kept its limbs for the whole sequence. The lab suppressed wound processing only on that temporary target. The middle and low cuts used targets with the usual wound reactions. Both took native hits. The lab scripts stay outside the mod.

The old fixed-height test could count a miss after the target fell. Tracking the actor's root position missed that change. Diagnostic captures showed one blade passing about 80 cm above the fallen body. Other enemies leaned out of the path and recovered in time for the next swing.

Run `python edition/tests/swipes.py` from the repository root with Rust available. The replay suite exercises contact from guard to tip, delayed hand and wrist poses, rapid returns, repeated presentations, tracking resets, solver rebound and false hits. The same 28 tests produced six failures against r151 and none against r152.

## Headset check

Alternate forehand and backhand cuts on a moving enemy, then try a wrist flick and a thrust. Repeat with Sandevistan and Kerenzikov. Check that each contact feels synchronized and that pulling away or holding the weapon still does not cause another hit. The simulator cannot verify physical controller tracking or haptic feel.
