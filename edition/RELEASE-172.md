# Cyberpunk VR 2.50 · Beta Patch r172

**[Download the r172 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r172/CyberpunkVR-2.50-r172-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r172/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r172/edition/README.md#controls)

Use the PC version of Cyberpunk 2077 **2.50** with VR port **0.2.8.5**. Install the complete overlay above the base port in mod priority. Keep one active copy of the Beta Patch.

## Executions

- **Knife.** Unlock Act of Mercy. Hold the weapon trigger (right by default) and stab a marked enemy. The stab counts as hit one. Pull back and drive the knife in again for each new hit. A head hit can end the execution immediately, including on the opening stab. Throwing a knife still uses the instant finisher.
- **Katana and Mantis Blades.** With Bladerunner rank 3, face a marked enemy within three meters, release both grips and triggers, and thrust both hands forward together. The gesture starts the timer. Your first contact counts as hit one.
- **Timing.** The world now runs at **50% speed** by default. Both combos give you up to **five real seconds** and **ten hits**. The first head hit, last strike or timeout finishes the target. You can still sever an arm and continue.
- **Feedback.** The electronic cue, native Berserk visual and temporary protection also apply to the knife combo. Active Sandevistan or Kerenzikov can slow time further. Remaining implant effects continue when the execution ends. Katana and Mantis Blade contacts play the appropriate impact sounds through the melee audio system, even while normal damage is suppressed.

Existing `cyberpunkvrport/blade-settings.json` overrides still apply. Remove `combo_speed` and `combo_hits` or set them to `0.50` and `10` to get the defaults. Check the physical melee hit volume if strikes sound quiet. The opening cue uses effects volume.

## Reflections in VR

This build reduces the brightness change on reflective surfaces as you turn your head. The stereo renderer rolls off bright reflections before blending them with the scene's fallback lighting. It keeps the reflected colors together and leaves dim samples alone. It does not change graphics preferences or require ray tracing.

On a repeated head turn in one storefront scene with **SSR High and ray tracing off**, the brightness range on a fixed patch of glass went from **14.2** before the patch to **8.7** with frame generation on and **8.4** with it off. These numbers are grayscale levels on a 0–255 scale, measured across six aligned left-eye captures. Different loads can show different ads and interior lighting. This is a reduction in one scene. Bright highlights can look softer. Reflections can still shift as objects leave the visible area.

To check on a headset, stand still facing a reflected neon sign, turn your head slowly in both directions and return to the starting angle. Also check wet pavement and mirrors for brightness and eye-to-eye consistency.

## Validation and known limits

The Rust workspace and VR plugin tests passed. The isolated game simulator exercised physical strikes, timing, the finisher cue and head finishes with frame generation on and off. Game-only audio captures were checked against the shipped impact sounds. The knife reached ten hits in both modes. In a separate low stabbing replay, the trace found the enemy without registering a body hit. That attempt did not start a combo. Test close low stabs, visual comfort and impact volume on a physical headset. Existing lint and formatting failures remain.

## Optional MO2 downloads

These four patches are unchanged from r171. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r172.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r172/Clear-Screens-VR-Sights-Compatibility-r172.zip)
- [Drug-Dealer-VR-r172.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r172/Drug-Dealer-VR-r172.zip)
- [Enhanced-Kerenzikov-VR-r172.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r172/Enhanced-Kerenzikov-VR-r172.zip)
- [Neuralware-Sandevistan-Duration-r172.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r172/Neuralware-Sandevistan-Duration-r172.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r172.zip
8103d8f3b34b2bdbaa22fd54a8756812300cf81d6700e74e897079398bf598a1  CyberpunkVR-2.50-r172-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r172.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r172.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r172.zip
```
