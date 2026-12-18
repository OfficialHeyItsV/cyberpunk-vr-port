# Eye tracking and scanner lock in r157

For Cyberpunk 2077 2.50 with the 0.2.8.5 loader. See the [camera and vehicle controls](SCANNER-156.md) for the full control list.

## Playing

Open the scanner and look at an enemy. With eye tracking active, you can keep your head still and look between enemies. If tracking drops out briefly, the scanner keeps your last gaze direction. If it stays unavailable, aim with your head.

Hold the right trigger to keep an enemy selected while looking away. Flick the left stick left or right to change targets. Center the stick between flicks. Press X to apply the selected quickhack. Release the trigger to return to free scanning.

## Changes

- The scanner measures the angle to a target using a unit gaze direction from the active camera. If native selection stays under the headset as your eyes move, it checks visible candidates within five degrees of the gaze direction.
- In a tight pair, an automatic correction requires the other target to be within 0.8° of the ray and more than 0.65° closer to it. Locked and manually selected targets take priority.
- The gaze filter holds the last sample for up to 225 ms. When tracking stays unavailable, the scanner looks for a head-directed target before clearing the current preview. It favors the nearer target when both centers fall within 22 cm of the ray. This distance is a selection heuristic.
- After a confirmed scan, the input timeout runs from the last valid report. Security camera gestures tolerate a brief gap of up to 250 ms on the same camera. A deliberate second press cancels the gesture immediately.

## Checks in the game

The same DLL ran twice in a separate game installation with simulated OpenXR gaze, head movement and controller input. I tested scanning on foot, through a security camera, in the driver and rear passenger seats and through a remotely driven vehicle. Eye tracking off means the gaze action was inactive. The lock tests used the right trigger. The scanner, HUD and quickhack menu had to agree at each selection checkpoint.

| Check | Frame generation off | Frame generation on |
| --- | ---: | ---: |
| Eyes only, head still | 30/30 | 30/30 |
| Head only, gaze unavailable | 25/25 | 25/25 |
| Opposite head and eye motion | 15/15 | 15/15 |
| Hold through head turns with gaze on and off | 70/70 | 70/70 |
| Hold through invalid, missing and recovered gaze | 15/15 | 15/15 |
| Eight-step stick sequences | 10/10 | 10/10 |
| Release to the head or eyes | 10/10 | 10/10 |
| Additional on-foot checks | 18/18 | 18/18 |
| Additional security camera selections | 40/40 | 40/40 |
| Repeated passenger approaches to a close pair | 10/10 | 10/10 |
| Continuous lock during sustained tracking loss | 4/4 | 4/4 |

In both runs an additional in-game quickhack command reached the locked enemy after the simulated eyes moved to the opposite side.

Earlier trials exposed a passenger scan interruption, a handoff to a farther enemy and a preview that could stick to a neighbor during a turn. The final runs passed the repeated tests. The original intermittent camera exit has no conclusive cause. These checks cannot establish physical eye tracker calibration, headset comfort or uninterrupted tracking between samples.

With frame generation off, four sustained tracking interruptions while unlocked settled on the head-directed target within 398–405 ms. The measurements include the blink allowance and sampling delay.

With frame generation on, four sustained tracking interruptions while unlocked settled on the head-directed target within 391–452 ms. The measurements include the blink allowance and sampling delay.

One unlocked sample in each mode spanned a target change. With frame generation off the menu log showed the new enemy before the next scanner sample 49 ms later. With frame generation on the HUD still showed the previous enemy in one sample and agreed at the next check 87 ms later. The HUD and menu are asynchronous. These intervals include measurement delay. No held lock switched enemies during an interruption.

Both runs also checked that a deliberate camera scan exit and reopening still worked. The scanner tests passed 35 offline checks, and the input suite passed 48.

The simulator and test fixtures remain in the separate QA workspace. The source includes tests for angular selection, front and rear target order, input timeouts and camera changes.
