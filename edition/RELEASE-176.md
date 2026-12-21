# Cyberpunk VR 2.50 · Beta Patch r176

**[Download the r176 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r176/CyberpunkVR-2.50-r176-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r176/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r176/edition/README.md#controls)

Use the PC version of Cyberpunk 2077 **2.50** with VR port **0.2.8.5**. Install the complete overlay above the base port in mod priority. Keep one active copy of the Beta Patch.

## Physical shards

When you pick up a supported shard, the case appears in your free left hand. You can put the case down at any point.

| Action | What to do |
| --- | --- |
| Take the shard | Reach for the case with your right hand. Press and release **right trigger**. The shard stays in your hand. |
| Insert | Move it to the port near either ear. Press and release **right trigger** there. Leave it in place while it loads. |
| Read or collect | After 2.4 seconds, messages open in the VR port's native reader. Close the reader when you're done. Reward shards apply their normal effect. |
| Remove | Reach back to the port. Press and release **right trigger** to keep the used shard in hand. |
| Drop or retrieve | Press **right trigger** again and release it to drop the used shard. Use **left grip** for the box. Use the same button near the dropped object to pick it up. |

A brief pulse marks each approach, press and release. Both hands pulse when loading finishes. A held trigger won't insert or discard the shard by accident.

## Changes since r175

- Ordinary message pickups and direct reads go through the same case interaction. Encrypted shards retain the port's encrypted reader. Story interactions that require a scripted pose keep their usual flow.
- Money shards pay out one at a time, even when two have the same item ID. Using a shard from inventory while a case is out cannot transfer that case's reward to the next item.
- Thirteen case designs distinguish messages, encrypted data, money, Solo, Headhunter, Netrunner, Shinobi, Engineer, perk points, attribute points, cyberware capacity, carrying capacity and other training. Both faces carry the emblem.
- A full case keeps its pending shard when you set it down. Drops follow the existing limits of eight objects, two minutes or 40 meters. An unopened shard can be offered again after the prop expires. Unread messages remain available in the journal across sessions.
- The four optional patches are unchanged. No graphics or input settings need to change.

## Validation

The isolated game test used simulated OpenXR hands with frame generation off and on. Each pass covered all 13 case designs and 16 load cycles, including a world message, the encrypted reader, a stacked money payout, dropping and recovering a full case, and retrieving both spent objects. The simulator recorded the haptic events. The hand-state tests also covered a thin floor and a real ledge.

Physical controller feel, the full encrypted hacking puzzle and individual quest scripts still need human playtesting. The installation and package checks cover the 2.50 configuration above. The 202 plugin tests passed. Test-target linting still reports four existing errors in the door panel tests. The library lint and workspace formatting baselines are unchanged.

## Optional MO2 downloads

These four patches are unchanged from r175. Keep your current copies if installed.

- [Clear-Screens-VR-Sights-Compatibility-r176.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r176/Clear-Screens-VR-Sights-Compatibility-r176.zip)
- [Drug-Dealer-VR-r176.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r176/Drug-Dealer-VR-r176.zip)
- [Enhanced-Kerenzikov-VR-r176.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r176/Enhanced-Kerenzikov-VR-r176.zip)
- [Neuralware-Sandevistan-Duration-r176.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r176/Neuralware-Sandevistan-Duration-r176.zip)

## SHA-256

```text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r176.zip
c4cd2b0b0b8f9f324f28d7d4847fc1685fb0a83425b1e28f57e87fe2e9f2a3b0  CyberpunkVR-2.50-r176-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r176.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r176.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r176.zip
```
