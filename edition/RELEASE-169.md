# Cyberpunk VR 2.50 · Beta Patch r169

**[Download the r169 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r169/CyberpunkVR-2.50-r169-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r169/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r169/edition/README.md#controls)

For Cyberpunk 2077 PC **2.50** with [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep your matching loader. Install the ZIP as a fresh MO2 mod above the base port in priority and disable older Beta Patch overlays. You can upgrade directly from r167. This release includes the r168 work.

## Gesture finishers

1. With **Bladerunner rank 3**, draw a katana or Mantis Blades. Weaken a hostile until the finisher marker appears. Face them within **3 meters**.
2. Release both triggers and both grips. Push both hands forward together from your chest. You can start the execution without touching the enemy.
3. Listen for the new sci-fi cue and watch for the native Berserk effect. Move within blade reach and slash or stab. The gesture itself uses none of your eight strikes.

You’re invulnerable for up to **four real seconds**. The world slows by **85%** to 15% speed. The first head hit, eighth strike or timeout finishes the enemy and ends your protection, whichever comes first. Arm cuts count as strikes and let you keep going.

### What changed since r167

- **r168 · Blade contact.** The marked enemy stays upright and in reach. Ordinary damage, knockback and secondary effects can no longer end the combo on the first hit. Each stroke uses its actual contact point, body part and striking hand. Arm wounds can sever a limb without killing the target. The finisher no longer adds an extra dismemberment at timeout.
- **r168 · Stabbing.** Thrusts stick longer than cuts. With a katana, pull back and drive forward again to register another stab, even if part of the blade is still inside. Tracking jumps and sideways motion don’t count as a new thrust.
- **r168 · Effects and cleanup.** The native Berserk visual marks the execution without spending a Berserk charge. Sandevistan and Kerenzikov keep their own timers. Any remaining effect continues when the execution ends. An expired implant stays off. Opening the scanner or pausing cancels the gesture, releases the target and clears pending police execution flags.
- **r169 · Timing and protection.** Gesture reach increased from about 2 to 3 meters. The default strike limit rose from five to eight and the default world speed fell from 50% to 15%. Active cyberware slowdown is accounted for so it won’t stack into an unintended near-freeze. The execution adds a temporary invulnerability modifier and removes it on completion or cancellation.
- **r169 · Sound.** A new stereo activation cue replaces the r168 sound. It follows the port’s effects volume and keeps its pitch in slow motion. Normal blade impacts retain their own sounds.

Existing `cyberpunkvrport/blade-settings.json` overrides still apply. To use the new defaults, set `combo_speed` to `0.15` and `combo_hits` to `8`, or remove those two overrides. [Blade settings](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r169/edition/INSTALL.md#blade-controls-and-tuning) cover the supported ranges.

## Wall running

**r168** restores one air jump after a wall kick. Press Jump during a wall run or within 0.20 seconds of leaving the wall. Release Jump, then press it again in the air. Holding it down preserves the extra jump. The second press adds height even on the way down, keeps your forward and outward momentum, and gives a sound and haptic pulse. Landing or catching the wall clears the previous jump state.

## Katana heat

**r168** rebuilt the eight heat stages around the curved cutting edge. Six adjoining bands wrap both faces of the bevel. The glow spreads back toward the guard as the blade heats up, with a hotter orange to pale-yellow tip. Blood staining remains separate. Native thermal blades such as Errata keep their own fire effect.

The new katana edge is in the main ZIP. The [optional blade visuals](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r169/edition/INSTALL.md#optional-blade-visuals) still require a separate download. Leave the 2.51 plugin disabled.

## Verification

In-game checks used simulated OpenXR controllers on PC 2.50 with frame generation on and off. The r169 runs covered both sides of the range limit, eight katana and Mantis Blade strikes, repeated stabs, arm cuts, a head hit as the opening strike and after an arm cut, timeout, scanner cancellation and cyberware recovery. The r168 runs covered wall kicks on both sides, holding Jump versus pressing it again and the heated edge. Physical controller feel and headset audio still need player feedback.

[Source changes since r167](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/compare/cp2077-2.50-r167...cp2077-2.50-r169)

## Optional MO2 downloads

These separate patches are unchanged from r167. Keep your existing copies if you already have them.

- [Clear-Screens-VR-Sights-Compatibility-r169.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r169/Clear-Screens-VR-Sights-Compatibility-r169.zip)
- [Drug-Dealer-VR-r169.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r169/Drug-Dealer-VR-r169.zip)
- [Enhanced-Kerenzikov-VR-r169.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r169/Enhanced-Kerenzikov-VR-r169.zip)
- [Neuralware-Sandevistan-Duration-r169.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r169/Neuralware-Sandevistan-Duration-r169.zip)

## SHA-256

~~~text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r169.zip
692e2b6323cb2b1ce2e5abaedc7c3fcfdafb2d973df7905e7b9ae5054379c981  CyberpunkVR-2.50-r169-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r169.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r169.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r169.zip
~~~
