# r141 for Cyberpunk 2077 PC 2.50

On eligible deaths, Ragdoll Physics Overhaul (RPO) can take control immediately. The VR patch keeps the [r140](INTERACTION-140.md) DLL and changes only [VRFall.reds](core/r6/scripts/VRInteraction/VRFall.reds) in the installed game. The rest of the r140 interactions and [r139 backports](BACKPORT-030.md) carry over.

## What could make a character snap to the floor?

The last pre-r140 game session loaded RPO 3.1.0 and Meat and Chrome 1.2b. The compiled scripts showed both handling deaths. The profile had RPO's animation skipping and pose protection enabled. Meat and Chrome's saved compatibility setting was on, but its edition check always returned false.

Meat and Chrome can disable physics before the other death callbacks run, then request a delayed fall. RPO checks whether the body can enter physics before protecting the standing pose during the transition. Those two paths can interfere. This is a confirmed overlap in the code. The session log lacked per-character tracing, so the exact sequence in a reported fall remains unverified.

A separate timing risk occurs during slow motion. RPO schedules a return to the resting pose under the body after one second of real time. At 5% game speed, the transition may have advanced only 50 milliseconds. A premature reset can show through while the game still blends the poses.

## How r141 handles it

- Remove r140's forced animation, its 140 ms real-time wait, its extra physics event and its override of animation fast-forward. The normal game task selects the reaction. RPO keeps its activation and retries. The native VR callback still waits for an active ragdoll before applying momentum.
- When both mods are installed, check RPO's eligibility and Meat and Chrome's combatant and special-animation rules. For a qualifying NPC, release the existing bracing, reaction and balance state, then answer `ShouldSkipDeathAnimation` during that NPC's `OnDeath` call. Meat and Chrome checks this before both locks and its scheduled transition. Other callers inside the same callback can also see that answer. Clear the flag on return. The patch leaves the game's persistent flags and the mods' files and settings untouched.
- With RPO installed, check its resting-pose reset only for a protected, active ragdoll. If less than half a simulation second has elapsed since activation, reschedule the reset once for the remaining interval using time dilation. The half-second threshold follows RPO's own check for a newly activated body. This timer never starts or postpones a fall.
- Both mods are optional. The hooks target the script APIs of the versions above. Recheck compatibility when upgrading either mod.

## Verification

The active profile included 234 enabled mods. All 1,886 installed redscript inputs matched the tested build. Compilation produced zero errors and the same two warnings as r140. Tests covered the full profile, each physics mod separately, neither mod and the base game scripts with the patch alone. The compiled call order placed the VR guard before Meat and Chrome. The regression check also rejected r140's forced animation path.

The review included RagdollPunk, Ragdoll Execution Fix, RELENTLESS, Takedowns, the port's body interactions and resolved animation assets. No other general override for standing deaths was identified. Special cases such as an already grounded NPC have separate handlers. Some packed resources had only numeric hashes. Script checks cannot exclude every native or animation interaction.

To check a compiled test bundle from the repository root, use a redscript CLI with bytecode output. Omit each flag for a mod absent from the test profile.

```powershell
redscript-cli decompile -m bytecode -i "D:/Test/r6/cache/final.redscripts" -o "D:/Test/hooks.reds"
py -3 -B edition/tests/falls.py "D:/Test/hooks.reds" --rpo --chrome
py -3 -B edition/tests/interaction.py
py -3 -B edition/tests/exercise.py
py -3 -B edition/tests/digits.py
```

### In-game checks still needed

Use the same save at normal speed, during Sandevistan and during Kerenzikov. Watch a standing character's first few frames of falling and the return to normal speed. Check for a continuous fall, one application of momentum and no second jump when the body settles. Compare with a seated or crawling character, a scripted death, a takedown and an existing body. RPO's optional debug log includes `VR141 | immediate RPO handoff` and `VR141 | kept live pose during blend` when those branches run.

## Build and rollback

Follow the [installation prerequisites](INSTALL.md) and use a fresh output folder on the `cyberpunk-2.50` branch. The public package uses the external drink mods listed in that guide.

```powershell
py -3 -B edition/package.py --external-drinks --wk "D:/Tools/WolvenKit.CLI.exe" --game "D:/Games/Cyberpunk 2077" --out "D:/Builds/r141"
```

Close the game before changing builds. Keep a complete backup of the previous mod. To revert from r141 to r140, restore the r140 ZIP using Replace in MO2 or restore just `r6/scripts/VRInteraction/VRFall.reds` from the same r140 installation. The previous source revision is `5c01b02`.
