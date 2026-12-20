# Cyberpunk VR 2.50 · Beta Patch r170

**[Download the r170 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r170/CyberpunkVR-2.50-r170-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r170/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r170/edition/README.md#controls)

For Cyberpunk 2077 PC **2.50** with [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep your matching loader. Install the ZIP as a fresh MO2 mod above the base port in priority and disable older Beta Patch overlays. You can upgrade directly from r167. This release includes the r168 work.

## What changed since r169

### Gesture finishers

1. With **Bladerunner rank 3**, draw a katana or Mantis Blades. Weaken a hostile until the finisher marker appears and face them within **3 meters**.
2. Release both triggers and grips, then push both hands forward together. The cue and Berserk effect signal the start.
3. Slash or stab up to **ten times in five real seconds**. The opening gesture costs no hits. A head hit, the last strike or timeout ends the execution. You can still cut off an arm and continue.

You remain invulnerable during the execution. By default the world runs at 15% speed. Any remaining Sandevistan or Kerenzikov effect resumes afterward. Ordinary strike finishers keep their previous timing. Existing settings can lower the hit count. Remove the `combo_hits` override or set it to `10` in `cyberpunkvrport/blade-settings.json` for the full limit.

### Wall movement

- Hold grip and trigger on a planted Mantis Blade while moving along the wall. The run checks the wall at three heights and diagonally ahead where a side probe misses. It follows shallow bends and tolerates hand movement across your body.
- Look where you want to go and press Jump during the run or within 0.20 seconds of leaving it. Looking slightly up adds height. Your kick keeps enough outward motion to clear the wall. Release grip and plant again to catch the next wall. Release Jump and press it again in midair to use the extra jump.

### Blades and lunges

- Hybrid is disabled, including the old configuration and console switch. A trigger flick with a gun or katana equipped can no longer deploy a free-arm blade. Equip Mantis Blades directly.
- Locked Flash lunges increase landing clearance gradually from 35 cm at close range to 90 cm at 8 meters. Beyond 14 meters the leap also reserves up to 28 cm for the last physics step. This reduces crowding on touchdown. Ordinary leaps and intentional takedowns retain their controls.

### Validation

Tested on PC 2.50 with simulated OpenXR input and frame generation both off and on. Six 21-meter lunges landed 0.97–1.18 meters from the target at first ground contact, with movement after touchdown. Follow-up strikes connected in both modes. The intermittent ground stall could not be reproduced consistently. Please report the distance, terrain and weapon if it returns. Physical headset feel still needs player feedback.

## Optional MO2 downloads

These four patches are unchanged from r169. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r170.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r170/Clear-Screens-VR-Sights-Compatibility-r170.zip)
- [Drug-Dealer-VR-r170.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r170/Drug-Dealer-VR-r170.zip)
- [Enhanced-Kerenzikov-VR-r170.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r170/Enhanced-Kerenzikov-VR-r170.zip)
- [Neuralware-Sandevistan-Duration-r170.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r170/Neuralware-Sandevistan-Duration-r170.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r170.zip
7cf74087b47d941a15ba146da598f81132974cf284819437eb265c9c2dc2b75b  CyberpunkVR-2.50-r170-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r170.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r170.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r170.zip
```
