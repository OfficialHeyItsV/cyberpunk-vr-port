# Cyberpunk VR 2.50 · Beta Patch r174

**[Download the r174 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r174/CyberpunkVR-2.50-r174-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r174/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r174/edition/README.md#controls)

Use the PC version of Cyberpunk 2077 **2.50** with VR port **0.2.8.5**. Install the complete overlay above the base port in mod priority. Keep one active copy of the Beta Patch.

## What changes in play

- **Fast katana cuts.** A glancing slash can still land as the blade leaves an enemy if the game rejected the first contact. A successful slash cannot deal a second hit from that retry. Blade reach stays the same.
- **Physical hands.** Closely spaced animation updates now count elapsed time once. Hands can slide along a surface while movement into it stays constrained.
- **Stick clicks.** With the in-game VR menu disabled, pressing both sticks passes through to gameplay. Closing the separate settings panel still waits for the controls to return to neutral.

## Stability and maintenance

- Register world listeners outside the state lock so an immediate callback can safely return to the port. Discard stale registrations after a world change.
- Preserve processor flags and stack unwinding across the photo and save-thumbnail hook. Test both the active Rust assembly and the MASM reference.
- Release an early-cancelled GPU diagnostic timer promptly. Make pointer validity requirements explicit at Rust and engine boundaries.
- Align C++ comparison code for room-scale movement, steering, weapon transforms and graphics passes with the active implementation. Check the final row of GPU comparisons and eye-boundary blending. No graphics preset changes.
- Restore additional native test projects and clear the errors from both Clippy runs. The [maintenance checklist](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r174/TECH_DEBT.md#r174-checklist) records the remaining work.

## What was tested

- 1,319 Rust workspace tests and 201 plugin logic tests passed. Two fixture-dependent tests passed separately. Native tests had 730 passes and three existing failures covering the launcher, pose and swimming checks. Some native tests still lack a runnable build. The historical Lua hand solver check remains unresolved.
- The isolated 2.50 game simulator ran with frame generation off and on. Each mode registered 96 of 96 intended cuts and zero of 12 deliberate misses on the targeted blade course. In six separate fixed-input runs per mode, the game confirmed 150/156 planned swings with frame generation off and 153/156 with it on. Some missed the animated damage shapes. The remaining misses need further investigation.
- The extended run passed 179 of 179 checks with frame generation off and 178 with it on. One check sampled a head finisher after protection ended and before the game marked the enemy dead. Event logs confirmed one strike and death on the following sample.
- The consumable sweep passed 169 of 169 items with frame generation off and 168 with it on. The original route missed Hot Roddy's angled mouthpiece. A follow-up aimed at the spout completed all three sips on 12 pouches in each mode using the same game build and checks.
- A 12-hour in-game menu skip showed no persistent slowdown in the sampled windows. Physical headset timing, haptic feel, mirrored controls with frame generation, and long-session stability still need hardware checks. No headset FPS improvement is claimed.

## Optional MO2 downloads

These four patches are unchanged from r173. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r174.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r174/Clear-Screens-VR-Sights-Compatibility-r174.zip)
- [Drug-Dealer-VR-r174.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r174/Drug-Dealer-VR-r174.zip)
- [Enhanced-Kerenzikov-VR-r174.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r174/Enhanced-Kerenzikov-VR-r174.zip)
- [Neuralware-Sandevistan-Duration-r174.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r174/Neuralware-Sandevistan-Duration-r174.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r174.zip
89fe654e424a7e2f64a656c2901d51e8e4a22e3ee779de395a664c6b114d9db0  CyberpunkVR-2.50-r174-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r174.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r174.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r174.zip
```
