# Cyberpunk VR 2.50 · Beta Patch r173

**[Download the r173 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r173/CyberpunkVR-2.50-r173-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r173/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r173/edition/README.md#controls)

Use the PC version of Cyberpunk 2077 **2.50** with VR port **0.2.8.5**. Install the complete overlay above the base port in mod priority. Keep one active copy of the Beta Patch.

## What changes in play

- After a long frame, tracking starts from the current headset position. If you pause while pressing into a wall, blocked movement no longer turns into a step on resume.
- Fast katana return strokes can register when the game and controller report the same motion at different times. A late endpoint has one new sample to confirm the arc. A tracking jump by itself cannot deal damage. Range, anatomy and armor rules still apply.
- Unloading a world invalidates old spawn callbacks before releasing the old handles. A late despawn from the previous world can no longer remove a new prop with the same ID.

The [r172 execution controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r173/edition/RELEASE-172.md#executions), reflection changes and graphics options carry forward. This update changes the plugin DLL only. It keeps existing settings, requires no new dependency and targets Cyberpunk 2077 **2.50**.

## Engineering

- Run selected execution and physics callbacks outside the shared finisher lock. Preserve the impulse queue's two simulation ticks, delivery order and reentrant contact handling.
- Reserve render data before reading a completed replay. Scope mutable access to the owner of a write slot, preserve independent readers and document pointer lifetimes at selected Rust and C++ boundaries.
- Separate scanner button routing, body offsets, magazine ownership and vehicle settings parsing into tested functions. Repair the standalone movement layout check, hook fixtures, capture fallback and offline optics build.

## What was tested

- With frame generation **off and on**, the isolated in-game simulator passed all 179 extended checks and all 169 consumable records in each mode. Katana and Mantis Blade body combos reached ten registered hits. A blade strike to the head ended the execution early. Wheel selection, free-hand healing, pickups and shoulder storage were exercised.
- In the matched burst test, 36 of 36 strikes landed per mode. In separate conventional swing trials, 102 of 104 expected contacts landed per mode. Some intermittent misses remain, including sweeps that touched the broad enemy outline without crossing a damageable body part. All 48 deliberate swings through empty air stayed harmless.
- Automated Rust checks passed in the workspace and plugin configurations. The standalone native suite still has 14 previously failing cases, three blocked cases and 520 cases without runnable commands. The [maintenance checklist](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r173/TECH_DEBT.md#r173-checklist) lists remaining issues.

**Headset checks still needed.** Confirm tracking on resume, controller feedback, fast return strokes and long-session frame pacing on your hardware. Left-handed testing is limited to frame generation off. This release makes no FPS or GPU latency claim.

## Optional MO2 downloads

These four patches are unchanged from r172. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r173.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r173/Clear-Screens-VR-Sights-Compatibility-r173.zip)
- [Drug-Dealer-VR-r173.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r173/Drug-Dealer-VR-r173.zip)
- [Enhanced-Kerenzikov-VR-r173.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r173/Enhanced-Kerenzikov-VR-r173.zip)
- [Neuralware-Sandevistan-Duration-r173.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r173/Neuralware-Sandevistan-Duration-r173.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r173.zip
e43f6657dd37ece8e5537e7590c48e9688999d92fb822738a26fec4aeeb0019a  CyberpunkVR-2.50-r173-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r173.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r173.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r173.zip
```
