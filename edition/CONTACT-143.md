# r143 for Cyberpunk 2077 2.50

Katana swipes can register anywhere from the guard to the tip, regardless of which face is leading. A wrist turn can start a swipe. Holding still does not repeatedly apply damage. A living NPC can briefly recoil at the point hit. The physical melee controls in F10 still set strike speed and flinch strength.

## Implementation

- The katana uses the posed endpoints and a minimum span from the common model. Its tracked input follows the Mantis approach to speed, combining controller translation and rotation with player-relative pose movement. Duplicate tracking epochs cannot advance the hit history.
- Each turn uses up to twelve continuous sweeps, with angular steps of at most 15 degrees when the rotation plane is known. A short backward margin on the lookup ray handles contacts exactly on a frame boundary. Only a crossing of an actual game hit shape can register. The final pose decides whether another crossing can start. Genuine reversals have a separate travel and time test.
- Each validated blade damage event can start one bounded displacement using its hit zone, position and local travel. Katanas measure speed at the contact station using tracking time. The extra pose uses a monotonic clock, releases when the character goes down and leaves the normal game reaction and ragdoll systems in place.
- The [official 0.3.0 release](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.0) retains the existing thrust, joint and extraction mechanics. The 2.50 D6 compatibility checks remain in place. The 2.51 addresses are incompatible.

## Verification and limits

Run `py -3 -B edition/tests/swipes.py` with Rust available. The harness compiles the production sweep and geometry with synthetic tracking and mocked scene queries. The rate matrix covers 15–240 Hz, one to four presentations per pose, 3–29 m/s, both directions and three stations. Additional cases cover outer arcs, true return motion while overlapping, duplicate contacts, jitter and delayed callbacks. A boundary miss at 200 Hz reproduced before the lookup fix.

The test varies input cadence and repeats poses. It cannot run a GPU frame generator or recreate every in-game scheduling delay. Two identical samples cannot reveal a whole intervening out-and-back motion. An exactly opposite pair of axes has no unique sweep plane. Tracking discontinuities reset history.

For live verification, compare frame generation off and on at matched game rates. Check fast swipes and wrist turns at normal speed and under Sandevistan and Kerenzikov. Compare reactions on different parts of a standing character and watch the transition to ragdoll. Check the flinch toggle, stabbing and release, Mantis Blades and both hand configurations.

## Build and rollback

Use [the build prerequisites](README.md) on the `cyberpunk-2.50` branch. Run the package command in a new directory.

```powershell
py -3 -B edition/package.py --external-drinks --wk "D:/Tools/WolvenKit.CLI.exe" --game "D:/Games/Cyberpunk 2077" --out "D:/Builds/r143"
```

Close the game before installing. Restore the complete previous installation or its `cyberpunkvrport/cyberpunkvrport.dll` to revert from r143 to r142 (`4187de8`).
