# Cyberpunk VR 2.50 · Beta Patch r171

**[Download the r171 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r171/CyberpunkVR-2.50-r171-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r171/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r171/edition/README.md#controls)

For Cyberpunk 2077 PC **2.50** with [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep your existing loader. Install the ZIP as a fresh mod in MO2 with higher priority than the base port. Disable the previous Beta Patch entry. You can return to [r170](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r170) by switching those two entries back.

## What changed since r170

- **Shoulder stow.** A brief tracking dropout while holding the same item over your shoulder no longer repeats the entry vibration. Releasing your grip without a current hand position cannot put an item in your backpack.
- **Gesture finishers.** Interrupting an execution releases its claim on a living target. The time adjustment checks that it still belongs to the same execution after querying an implant. The five-second window, ten-hit limit and existing controls remain unchanged. Hybrid stays disabled.
- **VR startup and shutdown.** Partial OpenXR initialization now unwinds unpublished objects. A timed-out worker retains its dependencies until shutdown is confirmed.
- **Rendering.** The desktop mirror waits for confirmed GPU fence completion before reusing resources. Capture rechecks progress after a wake. Frame-pacing counters and resource lifetime handling were corrected.
- **Maintenance.** Removed unused work from the magazine update, consolidated controller sample expiry and gaze smoothing, and tightened checks at native boundaries. The packager verifies inventory and ZIP contents before publishing a new file. Host graphics tests now share ordered D3D12 debug initialization.

The main ZIP changes only the plugin DLL from r170. It retains the same game requirements, controls, item assets and configuration. The four optional patches remain separate.

## Validation and known limits

The isolated Cyberpunk 2.50 simulator ran 46 candidate sessions and two r170 control sessions. The full gameplay checks reached 179/179 in each frame generation mode. The first run with frame generation off missed three implant-expiry checks before a successful replay. All 169 consumable records completed in each mode. The Rust workspace passed 1,310 tests, with two opt-in fixture checks run separately. The plugin logic suite passed 189 tests.

Some sparse sword swings and one short Tanto strike missed. Simultaneous Mantis impacts sometimes lacked distinct haptic records. An initial wheel selection and an inhaler charge check also need hands-on follow-up. Some older native and script fixtures, Clippy and workspace formatting still fail. Left-handed testing used frame generation off. Physical headset feel, long-session stability and hardware pacing need further testing. No frame-rate gain is claimed.

See the [testing guide](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r171/TESTING.md), [maintenance checklist](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r171/TECH_DEBT.md) and [timing comparisons](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r171/PERFORMANCE.md).

## Optional MO2 downloads

These four patches are unchanged from r170. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r171.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r171/Clear-Screens-VR-Sights-Compatibility-r171.zip)
- [Drug-Dealer-VR-r171.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r171/Drug-Dealer-VR-r171.zip)
- [Enhanced-Kerenzikov-VR-r171.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r171/Enhanced-Kerenzikov-VR-r171.zip)
- [Neuralware-Sandevistan-Duration-r171.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r171/Neuralware-Sandevistan-Duration-r171.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r171.zip
20866b5c741c6172c55ead44fe7739ae3733736796e5e554a65b589b258ea1b4  CyberpunkVR-2.50-r171-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r171.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r171.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r171.zip
```
