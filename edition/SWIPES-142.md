# r142 for Cyberpunk 2077 PC 2.50

This update changes the native VR plugin. It carries forward [r141](FALLS-141.md) and the 0.2.8.5 loader. The current test profile uses Ragdoll Physics Overhaul without Meat and Chrome.

## What changes in play

- Quick return swipes with handheld swords can register while the blade is still crossing the previous contact. They also work when time slows down. Resting the controller in place should not cause repeated hits.
- The base and tip of the visible blade are covered more consistently. Short swipes and follow-throughs allow a wider range of angles. Existing backhand gestures and the configured hand-speed requirement still apply. Mantis Blades retain their separate contact system.
- The laser follows the updated weapon pose. Both eyes, the visible beam and the dot use the same visual sample. The launcher's separate display path and the game's aiming and damage providers are unchanged.

## What was wrong

The sword path discarded the entire frame when an old contact separated. It could also reject a genuine return starting inside the existing overlap, where a fresh entry ray may be absent. Two rapid crossings could share a record and the second callback could invalidate the first. A separate follow-through path passed zero motion to the alignment calculation, so it could never satisfy its own direction test. Movement sampling, contact response and retries used a mix of real time and game time.

The installed Melee Attacks Fixes And Enhancements mod changes the attack records and the ordinary melee state machine. The VR mechanic creates its own effects from those records. The replay reproduced the missed contacts inside VR code without any third-party hooks. That identifies port-side bugs without ruling out every interaction during play. No other mod or gameplay preset was edited.

The katana's optional attachment marker could also leave the generic 35 cm fallback in use. The new fallback uses the end section of the common katana mesh recorded in [weapon_shapes.json](../rust/crates/cvr-ffi/src/mechanics/hand_collision/weapon_shapes.json). A valid model-specific marker still takes priority.

## Implementation

[Swipe detection](../rust/crates/cvr-ffi/src/mechanics/blade/swipe.rs) checks real controller travel. A reversal during overlap requires at least 4.5 cm of signed return travel and 45 ms since the original contact. A new sweep must still intersect the target's current hit shapes. The engine keeps control of damage and protection. Previously separate crossings can each be claimed once even when the callbacks arrive out of order. Late acknowledgements cannot replace a newer attachment.

The sword path uses shorter hand samples, starts the segment 3 cm above the grip on long blades and uses a 0.20 alignment threshold for forward edge movement. The grip-speed setting, contact checks and joint requirements still apply. A follow-through on a free blade requires fresh movement after settling. Contact and carry-through timing for handheld melee now uses a monotonic clock. The simulation still controls the body's response.

With the built-in loader, the main-thread Running callback refreshes the overlay after the game updates the pose. It rechecks the active item ID and reads the transform without repeating the gameplay update. The earlier sample stays available as a fallback. Camera matching previously tolerated nearly one degree of rotation or two centimetres of hand displacement. It now yields to the newer pose when the hand moves. The renderer checks cached depth against that same pose.

## Checks

Run these from the repository root with Python and Rust available.

```powershell
py -3 -B edition/tests/swipes.py
py -3 -B edition/tests/interaction.py
py -3 -B edition/tests/exercise.py
py -3 -B edition/tests/digits.py
```

The swipe test compiles the actual Rust sweep and capsule geometry with a simulated scene query and mock game callbacks. It checks contact near the base, middle and tip, return passes, jitter, delayed callbacks and sampled motion at 45–144 Hz. Running the previous sweep against the replay reproduced misses. The previous laser selector also failed the small-motion test. These checks do not simulate engine scheduling, headset presentation or every modded item.

**Headset checks remain open.** Compare rapid return passes at normal speed and during Sandevistan and Kerenzikov. Check stationary contact, quick changes of direction, one-handed and two-handed grips and a switch to Mantis Blades. Watch the laser while moving the hand with the head still, then turn the head at the same time. Check both eyes, aiming, switching items and holstering.

## Install or revert

Use [the installation prerequisites](INSTALL.md) and the `cyberpunk-2.50` branch. Build the public-format ZIP in a new directory.

```powershell
py -3 -B edition/package.py --external-drinks --wk "D:/Tools/WolvenKit.CLI.exe" --game "D:/Games/Cyberpunk 2077" --out "D:/Builds/r142"
```

Close the game before installing. To return to r141, restore the previous mod folder from a complete backup or restore its `cyberpunkvrport/cyberpunkvrport.dll`. The previous source revision is `29e5afb`.
