# CyberpunkVR Port - V's Tweaks · r177 (2.50)

**[Download the MO2 installer](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r177/CyberpunkVR-Port-Vs-Tweaks-2.50-r177-MO2.zip)** · [Installation](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r177/edition/INSTALL.md) · [Controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r177/edition/README.md#controls)

## For players

Use Cyberpunk 2077 PC **2.50** and [VR port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Give the installer higher priority than the base port in MO2 and disable the previous Beta Patch. This release has one installer. The [player guide](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r177/README.md#for-players) covers combat, wallrunning, hacking, shards, food and healing.

### Wrist link

- Bring your free right hand to your left wrist. Hold right trigger, guide the plug to the opening and release when it seats. Let go early to retract the cable.
- Two antenna ports used to take the plug sideways. The large router accepted it under a blank panel. The plug now follows the visible socket, including when you turn your head.
- Reaching down to a low access point works even when your character's arm stops just short. The plug still has to be close to the opening.

## For developers

Compared with [r176](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r176), only the two VRLink Lua scripts change in the installer. The DLL, loader, redscript eligibility checks and neck shard controls are unchanged. See the [runtime and source map](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r177/README.md#for-developers).

- The device adapter transforms the socket center and insertion axes into world space using the mounted component or a measured offset for integrated housings. Unknown models retain the existing slot logic.
- At full extension, the input path can correct the tip using the displacement between the tracked controller and the avatar's palm. This correction requires valid tracking and stays inside the existing approach zone. The snap radius and cable length are unchanged.

### Validation

Simulated OpenXR hands in the 2.50 game tested 24 access-point configurations with frame generation off and on. In both passes all 23 available configurations accepted a plug. The quest-only NetWatch truck refused access outside its mission. Releasing early and retrying also worked. In a separate pass with frame generation off, all 23 accessible setups opened the native hacking screen and returned control after exit. On 20 devices with measurable openings, the seated plug was within 1 mm of the measured center. The two loot-container fixtures and the corpse fixture used their native slots.

The [Lua regression test](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r177/tools/hand_tests/wrist_link.lua) covers mounting rotations, fallback slots, reach limits and tracking loss. Physical controller feel, mission-specific placement and completing the hacking puzzles still need headset testing.

### Installer SHA-256

```text
b083805d4bc1fa26e5863a14a37717c85b1f008c754d23cc4ba57bc453e10aaa  CyberpunkVR-Port-Vs-Tweaks-2.50-r177-MO2.zip
```
