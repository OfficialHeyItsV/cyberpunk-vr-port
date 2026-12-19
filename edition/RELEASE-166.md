# Cyberpunk VR 2.50 · Beta Patch r166

**[Download the r166 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/CyberpunkVR-2.50-r166-MO2.zip)** · [Installation and source build](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r166/edition/INSTALL.md) · [Controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r166/edition/README.md#controls) · [Compare r160 to r166](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/compare/cp2077-2.50-r160...cp2077-2.50-r166)

For **Cyberpunk 2077 PC 2.50** and [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep the 2.50 loader. This unofficial release covers all changes since r160.

**Upgrading from r160** — Close the game, install the main ZIP as a fresh MO2 entry, disable the old Beta Patch and give r166 higher priority than the base port. Keep one active copy of the VRConsume scripts. GitHub’s automatic source archives are for developers.

## Mantis Blades and traversal

- **Wall running** lasts up to **3.52 seconds**, twice as long as before. Plant one extended blade while airborne, hold grip and pull sideways opposite your travel direction. A running catch also works. The extra time comes from a level stretch near the top of the run.
- **Tap Jump** while running or within **0.20 seconds** of leaving the wall. The kick pushes you away and upward while preserving forward momentum. Release grip before planting again. The original push-off and backflip gestures still work.
- **Climbing** now keeps the wrist and blade tip planted while your body follows your pull. Move toward or away from the wall to adjust your reach. The knees face the wall and flex with distance. The balls of the feet stay against the surface.
- **Launch upward** by pulling both hands down quickly and releasing both grips together. Two contributing arms double the vertical takeoff speed. A brief offset between the releases still counts. One-arm launches keep their previous strength.
- **Ledges and ceilings** are easier to reach. A clear ledge can catch you while pulling up or rising after release. The game checks the landing surface and overhead space before moving you across. On a ceiling, pull your hands down to draw yourself closer or push them up to lower yourself. Plant the next blade on the wall to turn a corner.
- **Wall-run animation** banks the body away from the wall, pitches the chest forward and times the footfalls to distance traveled. The wall hand opens, the free arm balances the stride and the headset view stays level.
- **Guard** by crossing both blades or raising both hands near your face. Lowering them releases the guard. An off-hand flick with a katana no longer produces a stray blade when hybrid mode is disabled.

## Flash and Thunderclap

- Face a visible combatant with the perk available and a katana or Mantis Blades drawn. Hold the weapon trigger for the segmented orange lock, in-game charge sound and haptic. Release for a second pulse and the jump. A deliberate turn cancels it.
- The targeting window now reaches **40 m** and includes unaware enemy combatants. Friendly NPCs and neutral bystanders stay excluded. Small head movements retain the same enemy. The game still checks the target and ability before launch.
- The jump follows an arc that rises more over distance and uphill. Low ceilings limit the rise. The landing leaves room to strike.
- A charged leap no longer hands the descent to an automatic aerial takedown. You can move and swing on landing. Intentional aerial takedowns and Bladerunner finishers remain available. Heading tracking resumes after scripted transitions.

## Melee, knives and healing

- **Katanas, knives and Mantis Blades** seat more securely on a thrust. A slower press can register damage. Enemy flinches no longer count as withdrawal, and a held contact cannot repeatedly score the same hit. Pull back to withdraw or deliberately cut sideways. Both arms can stab independently.
- **Katana follow-through** uses recent controller samples to validate fast movement. Sword blood drips stop after a short interval. Flick the blade to clean it. Thrusts and repeated contact with a falling enemy no longer force an extra dismemberment.
- **Sword blocking** is back on the off-hand trigger. With a knife, tap the weapon trigger to switch grips and tap again to keep rotating counterclockwise back to normal. Fingers open and close during the turn. Hold the off-hand trigger to spin into throwing position, then release to blend back. Grip stays available for handling objects.
- **Healing injectors** are easier to draw with Mantis Blades deployed. The wrist folds clear and the tip stays pinned to the selected body site. Seat it first, then make a fresh trigger press to dose. Pull it free and release grip to drop it. An already-held trigger cannot administer the dose. Occupied hands remain protected.

## Rendering and stability

- The 2.50 world UI hooks now check the game code before applying the VR projection and coverage corrections to signs, ads and devices. Atlas and coverage settings survive the first configuration rewrite. Restart after changing the atlas size.
- The D3D12 overlay checks the completed fence value before reusing work. GPU monitoring checks device removal and suspends NVIDIA telemetry if the device is lost. These safeguards address a failure path seen during scanning. They do not establish the cause of every crash.
- The main ZIP has **551 files**. The port DLL changed and the Flash lock archive and companion WAV were added. The live charge cue uses the game’s Mantis sound. The other 548 files match the r160 public package.

## Optional MO2 downloads

Install only the patches for mods you use. Install each as its own entry after its prerequisite. The main ZIP works without these optional integrations.

| Download | What it does |
| --- | --- |
| [Clear Screens 1.1.1](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/Clear-Screens-VR-Sights-Compatibility-r166.zip) | Preserves the VR sight reticles by overriding the exposure pass. Other screen assets stay in place. Unchanged since r160. |
| [Drug Dealer](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/Drug-Dealer-VR-r166.zip) | Keeps job markers from flickering with Objective’s HUD. The patch respects tracking and visibility filters. Replace the older Drug Dealer VR patch. |
| [Enhanced Kerenzikov](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/Enhanced-Kerenzikov-VR-r166.zip) | Hold the left stick click to end Kerenzikov. A tap leaves it running. The default hold time is 0.7 seconds. This existing script uses the repaired input in r166. |
| [Neuralware · Chipware Expansion](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r166/Neuralware-Sandevistan-Duration-r166.zip) | Extends an active Sandevistan effect when the game restores charge, including eligible kills. Only the amount restored counts, up to one full activation. It grants no extra charge. |

[Aftermath 1.0.1](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r166/edition/optional/Aftermath%20-%20VR%20Melee%20Patch/README.md) has a local patch builder. It suppresses loose organs on melee strikes and keeps gunshot, explosion and personal-item drops. Supply your installed copy of Aftermath. The generated override and individual vehicle and load-order fixes stay outside the main ZIP.

## Verification and limitations

Cyberpunk 2077 2.50 ran through an isolated MO2 profile with simulated OpenXR controls and frame generation both on and off. The final DLL passed the checks for wall runs and Jump timing, climbing poses, ceiling reach, ledge catches, two-arm launches, guarding, hostile and neutral targets, friendly exclusions and deliberate aerial takedowns. The full 3.52-second duration was checked in movement tests. The in-game test walls were shorter.

Earlier builds also exercised penetration, withdrawal, blood cleanup, injector use and Kerenzikov. One uphill attack missed with frame generation on and one earlier finisher setup crashed. The crash cause remains unconfirmed. The final counterclockwise knife direction was not retested. Physical headset comfort, controller feel and individual mod combinations still need player feedback.

<details>
<summary>SHA-256 checksums</summary>

| ZIP | SHA-256 |
| --- | --- |
| Clear-Screens-VR-Sights-Compatibility-r166.zip | `85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d` |
| CyberpunkVR-2.50-r166-MO2.zip | `e0e6faada36352ac5cac0663a9c8f9ecb912a612b567b3a1b5de9f58549b305f` |
| Drug-Dealer-VR-r166.zip | `1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c` |
| Enhanced-Kerenzikov-VR-r166.zip | `210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06` |
| Neuralware-Sandevistan-Duration-r166.zip | `158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a` |

</details>
