# Katana tracking with cyberware in r153

This update builds on [r152](CONTACT-152.md) for Cyberpunk 2077 2.50.

## What changed

A fast slash could begin with the controller on one side of the enemy and end on the other before the next game update. The tracking filter could treat that movement as a tracking jump, then suppress the return cut for 50 ms.

The XR thread now keeps the last six unsmoothed positions per hand on the existing hand lock. A katana sweep can consult this short history when an unusually large movement has no supporting hand motion in the preceding game frames. The intermediate grip must fall along the same path, in the same tracking space and within the sample window. This uses existing controller readings and adds no OpenXR calls. The normal blade sweep still needs to intersect a game hit shape.

A long backhand can also cross a previous path in one update. When the usual limit is exceeded, the detector requires a closely aligned return to a proven endpoint from the preceding 80 ms or a supporting intermediate XR grip.

A second problem occurred when a new XR update repeated the same grip position partway through a fast cut. The detector now allows one stationary update for up to 25 ms and then requires at least 6 cm of aligned follow-through. Repeated presentation of that same update cannot confirm a strike or consume the allowance. A separate 4 ms margin handles timestamp rounding and variation in the interval between two corroborating updates. Tracking loss, an origin change or an unsupported jump still cancels the candidate.

These checks apply to handheld katanas. They preserve the existing damage, stamina, haptic, hit reaction and cyberware settings. They cannot infer a path if the tracking system never reports enough motion to distinguish a strike from a tracking reset.

## How the build was tested

The standalone lab launched Cyberpunk through an isolated MO2 copy, with the port's XR frame generation off and on. The game ran the installed Apogee Sandevistan and Kerenzikov with the user's cyberware mods. Simulated OpenXR controls activated the implants and drove the default katana. The test checked the equipped item records, game time dilation reason, active buff, controller samples, accepted blade collisions, damage callbacks and health changes. The frame pacing log confirmed the configured mode. The frame generation run also logged the feature for both eyes. These tests do not cover third-party frame interpolation or physical headset tracking.

| Port frame generation | Active cyberware | Confirmed cuts | Deliberate misses with no damage |
| --- | --- | --- | --- |
| Off | Apogee Sandevistan | 21/21 | 4/4 |
| Off | Kerenzikov | 33/33 | 4/4 |
| Off | Neither | 10/10 | 4/4 |
| On | Apogee Sandevistan | 21/21 | 4/4 |
| On | Kerenzikov | 33/33 | 4/4 |
| On | Neither | 10/10 | 4/4 |

The repeated paths include a target with movement slowed to keep the geometry consistent. For selected paths the lab also suppresses wound processing on the temporary target. Separate trials keep normal wound reactions and include an enemy with no movement or wound restriction. Trials where the implant was inactive, the target died too early or tracking shifted out of alignment require a fresh run. The lab stays outside the installed mod.

Run `python edition/tests/swipes.py` from the repository root with Rust available to check the stroke logic independently. The 30 cases include grip samples between game frames, repeated packets, a repeated position followed by a cut, tracking spikes, recentering, stale movement and false contacts. The same cases reproduce three failures against the preceding release.

## Local verification record

The two final game sessions used the same plugin. All planned trials counted. Apogee slowed the world to 15% of normal speed and Kerenzikov to 40%.

The verified plugin has SHA-256 `06b38966fa95fb63faca5f48c8fab477ba65e39d645b0eccc463d70660d36dde`. The separate lab retains sessions `20261217-180648-game`, `20261217-181020-game`.
