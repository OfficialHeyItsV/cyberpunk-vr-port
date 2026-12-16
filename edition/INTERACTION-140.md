# r140 for Cyberpunk 2077 PC 2.50

This development build keeps [r139](BACKPORT-030.md) and its 0.2.8.5 base. Game 2.51 is outside this branch. Keep the DLL and both files in `r6/scripts/VRInteraction` together.

## Changes and headset checks

| What changed | How to check it |
| --- | --- |
| The menu now passes a scene camera only for its own pointer request. The wheel can use live controller tracking while the hand rig is unavailable. A fingertip beside the wheel no longer blocks a valid ray. | Change arm cyberware at a ripperdoc, stand up and hold Y. Point at several sectors and the outer choices, then release Y. Repeat after a second visit. |
| The laser setting stays in control through trigger aim and optical alignment. | With the laser on, try hip view, left trigger and physical sight alignment, then switch it off. Check both eyes and the independent sight reticle. |
| The overlay uses the newest hand pose when head poses tie or hand motion separates them. It rejects stale surface depths. | Look straight ahead while moving the controller back and forth across near and far scenery. Then keep the hand still and turn the head. |
| The ricochet preview uses the game's provider-based preview with the held item's pose. Eligibility, teardown, vehicle previews and the separate piercing preview stay with the game. | On a character with ricochet visuals unlocked, aim at a surface and turn the hand independently of the head. Check that the preview clears when aim ends and on equipment changes. |
| Eligible player-caused combat deaths enter the ordinary animation first. Physics can take over after 0.14 seconds of real time. [r141](FALLS-141.md) removes this delay. The VR force callback waits for physics instead of issuing its own immediate request. | Check standing enemies in normal speed and time dilation. Also check takedowns, occupied vehicles and pre-existing bodies. The new callback rechecks eligibility and skips an already active ragdoll. |
| Physical contact windows use a monotonic clock. A clear return swing can rearm after 55 ms in slow motion, with the existing 120 ms minimum at normal speed. A pending effect copy can bind only once to an eligible contact. | Test quick alternating gestures during Sandevistan and Kerenzikov. Hold continuous contact and confirm that it does not repeat. Test again after time returns to normal. |

## Verification

The release DLL retained the 3,017 exported names and ordinals from r139. The active profile compiled with the same two pre-existing script warnings before and after adding the two files. Local checks covered camera, host, body, input, rig, renderer, consumable and gesture logic. These checks cannot verify the appearance of the game in a headset or the exact timing of live physics.

Run the focused checks from the repository root with Rust and Python on PATH.

```powershell
py -3 -B edition/tests/interaction.py
py -3 -B edition/tests/exercise.py
py -3 -B edition/tests/digits.py
```

## Build and rollback

Follow [the installation prerequisites](INSTALL.md) and [the native build notes](BACKPORT-030.md). Build the mod-manager ZIP with the r140 checkout and a new output directory.

```powershell
py -3 -B edition/package.py --external-drinks --wk "D:/Tools/WolvenKit.CLI.exe" --game "D:/Games/Cyberpunk 2077" --out "D:/Builds/r140"
```

The public format relies on the two external drink mods listed in the installation guide. Keep your old mod folder or a full ZIP. To roll back, close the game and restore that complete folder using Replace in MO2. Merging can leave the two new scripts active with an older DLL. The previous source revision is `f72f407`.
