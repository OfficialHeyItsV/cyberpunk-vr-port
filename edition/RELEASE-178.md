# CyberpunkVR Port - V's Tweaks · r178 (2.50)

**[Download the MO2 installer](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r178/CyberpunkVR-Port-Vs-Tweaks-2.50-r178-MO2.zip)** · [Installation](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r178/edition/INSTALL.md) · [Controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r178/edition/README.md#controls) · [Source code](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/tree/cp2077-2.50-r178)

## For players

Use Cyberpunk 2077 PC **2.50** with [VR port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Install the ZIP as a fresh MO2 entry, give it higher priority than the base port and disable the previous patch. The wallrunning changes are built in. No separate wallrunning mod is required.

### Wallrunning

- **Start a run.** With Mantis Blades deployed, jump alongside a wall and hold grip and trigger on the hand nearest it. Look along the wall or pull your hand opposite the direction you want to travel. From a hanging grip, add trigger once your feet are clear of the ground.
- **Stay on the wall.** The run tolerates lighter grip pressure, a second blade brushing the surface, small seams and outward bends. A planted hand near your shoulder no longer draws a gun.
- **Switch to climbing.** Release trigger while holding grip. Pull yourself up or squeeze trigger again to resume the run. Pausing on the same grip preserves the remaining run time.
- **Steer the jump.** Look toward your landing and press Jump. Look back to reverse direction, or tilt your head up for extra height. Looking into the wall banks the jump away from it. You can still press Jump for 0.20 seconds after letting go. Release and press Jump again for your air jump.

## For developers

Only `cyberpunkvrport/cyberpunkvrport.dll` changed in the 560-file installer since [r177](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r177). The [source diff](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/compare/cp2077-2.50-r177...cp2077-2.50-r178) includes the input handling, wall queries, holster guards and regression tests.

- Traversal uses analog grip pressure and selects a single running hand before resolving climbing contacts. It checks for floor clearance at takeoff, samples the wall at three heights and probes ahead for obstacles. Adjacent outward faces can turn by approximately 45 degrees.
- The jump uses the current tracked head direction, preserves horizontal launch speed and maintains outward clearance. The existing 3.52-second run limit and follow-up jump remain in place.

### Source and builds

[Browse the tagged source](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/tree/cp2077-2.50-r178) or clone with the pinned submodules for a native build.

```powershell
git clone --recurse-submodules --branch cp2077-2.50-r178 https://github.com/OfficialHeyItsV/cyberpunk-vr-port.git
```

See the [native build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r178/edition/INSTALL.md#rebuild-the-native-plugin) and [package instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r178/edition/INSTALL.md#build-the-public-zip-from-source). GitHub's automatic source archives omit submodule contents. The game and upstream build inputs are supplied separately.

### Validation

209 plugin tests and 51 standalone rig tests passed. The combined test executable still lacks native engine symbols. The Release plugin linked and passed 32 in-game OpenXR simulator checks with frame generation off and the same 32 with it on. Physical headset feel remains unverified.

### Installer SHA-256

```text
87f4a75b093440ea78633d57449b95be10824f78065cd3fa7ba50be579fafb9b  CyberpunkVR-Port-Vs-Tweaks-2.50-r178-MO2.zip
```
