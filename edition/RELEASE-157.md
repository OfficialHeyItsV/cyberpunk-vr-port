# Cyberpunk VR 2.50 · Beta Patch r157

**For Cyberpunk 2077 PC 2.50 and Cyberpunk VR Port 0.2.8.5.** This cumulative update includes r149 through r157. You can upgrade directly from r148. Keep the matching 2.50 loader.

## Install or upgrade

1. Download **[CyberpunkVR-2.50-r157-MO2.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r157/CyberpunkVR-2.50-r157-MO2.zip)** under Assets. The automatic source archives are for developers.
2. Back up your profile and close the game. Keep the [base port](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) and the [required frameworks](INSTALL.md) enabled.
3. Install the ZIP as a new mod in MO2. Disable the older Beta Patch and duplicate VRConsume scripts. Enable r157 at higher priority than the base port. Other managers must deploy the four top-level folders at the game root.
4. To roll back, disable r157 and restore the previous patch and profile together. The [r148 download](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r148) remains available.

## What changed since r148

### Picking up, carrying and using items

- **[r149 · Catch and stow](PICKUP-149.md)** — Grip a nearby loose consumable or pull it toward you with an empty hand. It arrives ready to open and use, just like a weapon-wheel selection. If you released grip during the pull, the item still lands in your hand.
- Move an unused item behind either shoulder. Feel the pulse and release grip to stow it. If you already released grip, squeeze and release again over your shoulder. If you stow an opened item before using it, it stays open. A denied pickup or an occupied hand cannot create a duplicate.
- The first bite or sip spends one inventory unit. You can set the remainder down, retrieve it with grip and finish it. Partly consumed items, empty containers and loose portions cannot refill inventory. Gunfire, loose props and thrown consumables can knock dropped items around. Empty containers move more easily.
- **[r150 · Healing and pickup feedback](INJECTOR-150.md)** — Hold grip to draw the equipped injector from your neck. Seat the tip against your body or opposite arm, then squeeze trigger to press the rear button. If you were holding trigger already, release it first. One insertion can spend one charge. Pull straight back about 4.5 cm to remove it. Pulling away before pressing cancels the dose. Release grip to drop the device.
- Inhalers still use trigger at the mouth. The Health Booster kit syringe still uses contact. A free hand now gets one brief pulse on entering pickup range, even near several dropped items. Move away and return to feel it again.
- **[r151 · Inventory and controls](CONTACT-151.md)** — Pitorro can be stowed before the first sip. Permanent health, memory regeneration and stamina regeneration foods wait for physical use in VR. The weapon wheel follows your controller despite custom weapon grip angles. Physically crouching and standing updates V’s stance again.

### Melee and cyberware

- **[r151 · Katana contact](CONTACT-151.md)** — Cuts register from near the guard through the tip. Contact checks cover the blade at several points, including cuts that start inside a target. A real reversal can hit again. A blade bouncing across adjacent body parts should count once.
- **[r152 · Fast return cuts](CONTACT-152.md)** — Recent grip movement and wrist rotation can confirm a late blade pose or a quick backhand. A repeated frame, tracking reset or unsupported jump cannot confirm a strike. The blade still needs to intersect a body part.
- **[r153 · Slow motion](CONTACT-153.md)** — Katana tracking uses the last six raw grip positions per hand to recover fast motion between game updates. Trials included Apogee Sandevistan and Kerenzikov, with the port’s frame generation off and on.
- **[r154 · Hammers](CONTACT-154.md)** — The standard hammer and Sasquatch’s hammer now sit lower in the hand wrap for more reach. A second hand supports the shaft. Damage follows the steel head through fast turns. The handle can touch scenery without dealing damage.
- **Fists and arm cyberware** — Bare fists, Gorilla Arms, Mantis Blades and Monowire track strikes and impact feedback per hand. A new forward punch or return cut can hit again. Pulling a fist back, crossing several body parts in one swing or letting a weapon settle should not add another hit. Monowire can reverse while still touching an enemy. Knife, machete and club contact checks also received fixes.
- **Damage and recoil** — With **Damage follows swing speed** enabled, non-katana melee damage scales linearly with speed. At the default 5 m/s full-damage setting, 10 m/s gives 2× base damage before other modifiers. Gorilla Arms use 3.33 m/s. Katanas retain their existing curve. Faster, heavier blows increase local recoil and ragdoll impulse.

### Scanning and quickhacking

- **[r155 · Lock and switch](SCANNER-155.md)** — Hold right trigger to keep an enemy selected while looking around. A short tap still tags. The lock starts on the press and its outline appears after 300 ms. Flick the left stick horizontally to switch targets and recenter it between steps. D-pad left and right also work. Closely aligned enemies cycle by distance. Push the left stick up or down to select a hack and press X to apply it. Release trigger to resume free scanning.
- The scanner takes priority over smart weapon aiming. The outline and quickhack list follow the selected enemy. The reticle hides when the target leaves view and returns when you look back. If the target disappears, reacquire or switch deliberately. If the list is still changing, wait for the intended target to appear and press X again. The game still checks RAM, cooldowns and available actions.
- **[r156 · Cameras and vehicles](SCANNER-156.md)** — The same controls work through a security camera, in the driver or passenger seat and through a remotely controlled vehicle. The active view determines target direction, cover and range. Pan a camera with the right stick. Release the accelerator before locking. After closing the scanner, release trigger and center the stick before resuming driving. Holding X to apply a hack keeps you seated. Use a fresh hold of X to exit when parked, or B to end remote driving.
- **[r157 · Eye tracking](SCANNER-157.md)** — Look between enemies with your head still, or aim with your head when gaze is unavailable. Brief blinks retain the last direction. Longer tracking loss hands control back to head aim and favors the nearer enemy when two overlap. The scanner rechecks a close selection after a turn, preserves trigger locks and tolerates brief gaps in scanner reports.

## Verification and known limits

The final DLL ran in a separate game installation with simulated OpenXR inputs and the port’s frame generation both off and on. Across both modes, it passed 60/60 eye-only selections, 50/50 head-only selections, 140/140 lock checks during head turns, 20/20 stick sequences and 20/20 repeated passenger-seat approaches. Both test quickhacks reached the locked enemy while the simulated eyes looked elsewhere.

- One sample per mode caught the scanner and menu changing at different times after eye tracking dropped out. The next samples agreed 49 ms and 87 ms later. No held lock switched enemies during tracking loss. An earlier camera scan closed unexpectedly. That exit did not recur in the final runs.
- Leave room behind a remotely driven vehicle. In a close-range chase-camera test, V took damage and the connection ended. Park before holding X to exit a seat. Custom hammer meshes can differ from the two stock models.
- The tests used simulated tracking and scripted takeovers. Physical headset feel, calibration, mission-specific restrictions and every possible melee path remain unverified.

## Package and source

The full 544-file overlay includes the r148 artwork. Two files changed from the r148 installer, `cyberpunkvrport/cyberpunkvrport.dll` and `r6/scripts/VRConsume/VRWorldConsume.reds`. Install them together. The QA simulator and personal profiles stay outside the ZIP.

[Install and build instructions](INSTALL.md) · [Controls](README.md#controls) · [Revision history](HISTORY.md) · [Full source comparison](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/compare/cp2077-2.50-r148...cp2077-2.50-r157) · [Credits](CREDITS.md)

The SHA-256 checksum is attached beside the installer.

`50e71dce0d8f14338a6dbaf327868439c28245918733a3d3e68903dd14069c06`
