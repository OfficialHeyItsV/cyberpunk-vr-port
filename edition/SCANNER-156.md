# Camera and vehicle quickhacking in r156

Private build for Cyberpunk 2077 2.50, based on [r155](SCANNER-155.md).

## Controls

Take over a security camera, ride in a vehicle or take remote control of a car. Use the usual scanner gesture and look at a target.

| Action | Control |
| --- | --- |
| Keep an enemy selected while looking around | Press and hold the right trigger. If you were accelerating when you opened the scanner, release it first. |
| Change enemies | Keep the trigger held and flick the left stick left or right. Return to center for each step. Overlapping enemies are ordered by distance within their screen column. |
| Choose and apply a hack | Move the left stick up or down to choose a row. Press X when the list shows the intended target. |
| Resume scanning by sight | Release the trigger. |
| Resume driving | Close the scanner, release the trigger and center the stick before using those controls again. Once parked, use a fresh hold of X to exit a seat. B ends remote driving. |

A scan starts from the active view. The game can still interrupt a vehicle takeover if V takes damage. The port uses the camera’s position for range and cover checks on deliberate target changes. If a remote car fills the middle of its own chase view, the scanner checks for a visible target within five degrees of the gaze direction. Changing the controlled device clears the old lock.

The scanner reserves the trigger for locking and X for applying a hack. A held input cannot become a new accelerator, fire or exit command just because the scanner closed. The existing steering wheel input still takes priority when the driver grips the wheel.

## Verification


The same DLL ran in Cyberpunk 2077 2.50 with the port’s frame generation off and on. A separate OpenXR simulator supplied head movement and controller input. The test harness spawned a security camera, an Archer Hella and four enemies, two nearly in line. It started takeovers and seat changes through the game’s scripting interfaces.

| View | Lock samples with FG off | With FG on |
| --- | ---: | ---: |
| Security camera | 82 | 74 |
| Driver | 81 | 77 |
| Rear passenger | 80 | 77 |
| Remotely controlled car | 81 | 76 |
| On foot | 82 | 76 |
| **Total** | **406** | **380** |

The scanned entity, HUD target and selected hack owner stayed together with the menu open throughout those turns and leans. Each view also passed checks for cycling both ways through all four targets, scrolling the list, and sending a quickhack to the selected enemy while facing another direction. The camera also panned with the right stick and returned to gaze selection on release. The vehicle itself was scanned from outside and its hack list scrolled in both modes.

Driving tests covered acceleration, steering, braking and reversing from the driver’s seat and through remote control. Closing the scanner with the trigger held left the car stationary. Holding X to apply a hack kept V seated. The port’s steering input and vehicle panel gestures also ran in isolated Lua tests. The scanner suite passed 32 offline tests.

## Known limits

- **Stand clear of the rear of a remote vehicle.** With the test car’s center 4.3 m directly ahead of V in chase view, accelerating displaced V and caused damage that ended the connection. Both frame modes reproduced this with the scanner closed. The game logged `Attacks.AccumulatedDoTTick`. The source of that damage is unresolved. With the car 7.6 m ahead, or using V’s own view at the closer distance, both runs kept control. Moving V about 1.2 m sideways also worked in the frame generation test. The tested distances are approximate. This build keeps the game’s damage and disconnect rules.
- With frame generation on, a 0.7-second exit hold failed once while rolling backward. A longer hold worked when parked. All three parked retries with a 0.7-second hold worked.
- Physical controller feel, eye tracking, headset comfort, mission-specific restrictions and starting a vehicle takeover through the player’s hack menu still need a headset check. The tests used the game’s takeover state directly.
