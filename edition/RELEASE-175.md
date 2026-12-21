# Cyberpunk VR 2.50 · Beta Patch r175

**[Download the r175 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r175/CyberpunkVR-2.50-r175-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r175/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r175/edition/README.md#controls)

Use the PC version of Cyberpunk 2077 **2.50** with VR port **0.2.8.5**. Install the complete overlay above the base port in mod priority. Keep one active copy of the Beta Patch.

## Executions

| Weapon | How to start | Opening count |
| --- | --- | --- |
| Katana | With Bladerunner rank 3, hold the weapon trigger (right by default) and land a slash or stab on a marked enemy. | The hit counts as 1. |
| Mantis Blades | With Bladerunner rank 3, face a marked enemy within 3 meters. Release both grips and triggers and thrust both hands forward together. | The gesture starts at 0. |
| Knife | With Act of Mercy, hold the weapon trigger and stab a marked enemy. Thrown finishers are unchanged. | The stab counts as 1. |

Only Mantis Blades respond to the two-handed gesture. With a katana you can let go of the trigger after the hit. Continue swinging, or pull back between stabs. The controls follow your weapon hand in left-handed mode.

The existing execution cue, Berserk visual and temporary invulnerability apply. The default combo gives you five seconds at half speed and up to ten strikes, including the opening hit. A head strike can finish immediately. The last hit or timeout also ends the execution.

## Changes since r174

- A trigger-held katana hit takes the same protected path as a physical knife opener. It keeps the target in place for follow-up strikes and avoids starting normal penetration on the opening hit.
- Katana gestures cannot reserve a target. Switching weapons cancels the paired gesture.
- The main package changes only the plugin. Existing bindings and graphics settings stay in place. The four optional patches are unchanged.

## Validation

The isolated Cyberpunk 2077 2.50 simulator ran with frame generation off and on. Tests covered physical katana openers, swings without the trigger, the paired gesture with both weapons, knife controls, head hits, timeout and the interaction with time dilation. The first setup sometimes hit the enemy before trigger input. Follow-up tests positioned the blade before the enemy spawned. Across the runs, all 12 scenarios were verified in each mode. Slashes and stabs reached ten hits, a confirmed head hit ended on strike one, and an arm contact left the window open. Physical headset feel and left-handed controller placement still need a hands-on check.

202 plugin logic tests, 43 blade sweep tests and seven packaging checks passed. The targeted Clippy check reported no new diagnostics. The existing workspace formatting backlog remains.

## Optional MO2 downloads

These four patches are unchanged from r174. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r175.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r175/Clear-Screens-VR-Sights-Compatibility-r175.zip)
- [Drug-Dealer-VR-r175.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r175/Drug-Dealer-VR-r175.zip)
- [Enhanced-Kerenzikov-VR-r175.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r175/Enhanced-Kerenzikov-VR-r175.zip)
- [Neuralware-Sandevistan-Duration-r175.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r175/Neuralware-Sandevistan-Duration-r175.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r175.zip
e6bdd8de0b0cbe4b6ce70fd12000fa432d4b88967eac89881c21e16527a3566c  CyberpunkVR-2.50-r175-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r175.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r175.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r175.zip
```
