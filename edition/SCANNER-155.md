# Scanner and quickhacking in r155

Private update for Cyberpunk 2077 2.50, based on [r154](CONTACT-154.md).

## Controls on foot

| Action | Control |
| --- | --- |
| Choose a target | Open the scanner and look at it. Eye tracking works when available, otherwise the headset supplies the direction. |
| Hold a scan | Hold the physical right trigger. The lock starts on the press. The outline appears after 300 ms. A short tap still tags. |
| Read the list or look around | Keep the trigger down. You can lean, turn your head or use your usual turn control. |
| Change targets | With the trigger down, flick the left stick left or right from center. Return it to center before the next flick. D-pad left and right also work. |
| Choose a hack | Push the left stick fully up or down, then return it to center. Press X to apply the highlighted hack. |
| Return to gaze | Release the trigger. A D-pad selection made without the trigger also clears when you look more than 9 degrees away. |

The horizontal flick uses the existing scanner lock and stick navigation settings. If the stick is already deflected when you press the trigger, center it first. Sideways movement while locking is reserved for target switching. The right stick retains turning and the existing left-trigger zoom modifier.

If the locked enemy disappears, release and reacquire or explicitly select another target. A new enemy can appear under your gaze while the trigger is still down. Apply is blocked until you choose again. If you press apply during a target change and the list still belongs to the old target, press it again when the new list appears.

## What changed

The previous port held a direction while the game could change the entity used by the quickhack menu. The game thread now keeps one entity ID for the scan, outline and HUD. It signals the scanner board on handoff even when the native gaze already matches the new target. The upload guard checks the selected row’s owner. The game still checks RAM, cooldowns and available actions.

Scanner aim takes priority over smart weapon aim while scanning. The port rotates the targeting cone without writing a new headset pose. The reticle follows the held target directly and hides when it leaves view. Turning back restores it. The open quickhack list uses the game’s own Next and Prior controls.

Switching uses visible, registered scanner targets within 40 m. It orders columns relative to the camera, groups targets within 1.6 degrees horizontally and steps through those groups by distance. Right goes from front to back and left reverses the order. A step at the outer edge stays there. Turning away and switching from an off-screen lock starts near the new gaze. When a held trigger has no native target, a single narrow search checks for a visible candidate near the gaze.

## Verification

In the isolated game on the previous build, a 19-degree head turn transferred a held scan to another enemy. Turning beyond 90 degrees could close the list. The new DLL passed the following checks with frame generation off and on, using simulated OpenXR controllers and a real game save protected against writes.

- Four enemies, including two nearly aligned at 3.6 and 5.1 m. Both directions, edge stops, a sustained stick hold, 18 rapid switches per mode and release onto a new gaze target.
- Across 202 observations during turning and leaning, the scanner board, HUD and selected hack owner stayed on the locked enemy with the list open. Separate checks covered a 50-degree snap turn and return and turn suppression with the zoom modifier.
- Vertical stick navigation moved one row and returned. A real quickhack command reached the rear enemy while the view faced the left one. Removing the locked enemy blocked a subsequent command to the new bystander.
- With frame generation on, the scanner acquired and held an enemy while a drawn Yukimura smart pistol was pointed away.
- 29 offline tests passed. The test harness and temporary NPCs are separate from the installation.

Physical headset comfort, live eye tracking and mission-specific camera takeovers still need human verification. The runtime tests used the on-foot scanner.
