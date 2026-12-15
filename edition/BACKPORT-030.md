# r139 for Cyberpunk 2077 PC 2.50

This development build uses the [0.2.8.5 port](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5) and its original game loader. It carries forward the [r138 edition](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r138) with selected changes from [official 0.3.0](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.3.0), [commit c046606](https://github.com/dariulone/cyberpunk-vr-port/commit/c04660697626956f645e737e029d6c1fcff708f5). Headset testing is pending.

## What changes in play

- On foot, moving quickly across your room should keep the avatar under your headset. Running, turning, crouching, bending, climbing and sliding use the revised body poses. Looking down alone should no longer trigger a squat.
- You can change game settings through the VR menu and unequip cyberware at a Ripperdoc. Menu labels and descriptions come from the game.
- The update addresses stray crosshairs, accidental grabs near holsters and a script error that could leave health stuck near zero.
- Frame generation schedules its wait earlier so a fresh head pose can be used. The rendering changes target stutters, memory pressure and flashes from fog particles. Results still depend on the headset, runtime and graphics card.
- Food, drinks, medicine, hand interactions and optional integrations carry over from r138. No item, world placement, animation asset or sound in the consumables package was replaced.

## First launch

The upstream settings migration runs once when the submit-chain revision is below 2. It enables the submit chain and turns deferred presentation off. Reflex Off becomes On. On + Boost stays selected. The old 45 cm physical crouch default becomes 35 cm, with a 5 mm tolerance. Other custom depths stay in place. Save a copy of `cyberpunkvrport/config/vrport.ini` before launching. In MO2, check the winning file in Overwrite as well.

The quality region now shares its width, height and offsets across DLSS, FSR, variable rate shading and lighting. Existing explicit foveated dimensions take priority over legacy VRS dimensions. Foveated lighting starts off. The original Extreme setting, optional third and fourth zones, round center, individual shading rates and gaze calibration remain available. Round or extra-zone Super Resolution uses the edition compositor. The upstream rectangular two-zone path supports direct output. Ray Reconstruction uses upstream's four peripheral quality levels, with Extreme mapped to its lowest resolution.

## Implementation and compatibility

| Area | Implementation for 2.50 |
| --- | --- |
| On-foot alignment | Use the rendered camera sample and neutral neck-to-eye offset from the same model frame. After spine and bend placement, recompute forward kinematics and correct the remaining horizontal eye error at the hips before publishing body and hand anchors. Height and the physical collision ledger stay independent. |
| Tracking boundaries | A valid strict room-scale pair can cross the former 25 cm cutoff. Reject invalid or discontinuous samples above 1.5 m, fade during animation ownership and preserve separate handling for vehicles, ladders, water, full-body trackers, intentional dead zones and three-degree tracking. |
| Camera and scripts | Added `VRSetSceneOwnsCamera`, retained scene and vehicle ownership guards, and propagated the calling stack frame's ScriptGameInstance through script hooks. |
| Timing | Adopted phase locking, adaptation to GPU capture time, SteamVR period normalization and the updated interpolation scheduling. The existing once-per-frame Running callback paces the main thread on 2.50. The render thread remains the fallback. The 2.51 ReflexSleep detour is excluded. |
| Presentation | A dedicated deferred presentation thread drains queued submission work. Startup failure and pending work after timeout fall back to synchronous presentation. Shutdown suppresses new work and wakes the worker. |
| GPU | Five capture slots, serialized single-pass registration and shader compilation, prioritized main HUD and minimap residency, auxiliary panel eviction under the 20 GiB threshold and opt-in GPU diagnostics. The midpoint depth shader now uses the supplied motion vectors. Real frames keep their original depth path. |
| Foveation | Integrated eye-tracked DLSS Ray Reconstruction with direct side-by-side output and descriptor caching. Ported the compatible ambient occlusion, fog and deferred lighting paths. Reused the 2.50 upload registry and its buffer layout. |
| Shader scope | 95 overrides cover 78 light buffers, 3 ambient occlusion variants, 2 fog variants, 10 particle guards and 2 exposure shaders. Rebuilt 94 from 2.50 inputs. The luminance shader has a byte-identical source twin in the previous upstream release. Exposure adaptation normalizes against actual histogram weight. |

The 2.51 underwater composite, cross-eye SSR and hidden-area tile rewrites, ray-generation and denoiser coarsening, additional particle lighting stages and changed HUD and camera buffer layouts are excluded. The 2.50 implementations stay in service. The exposure and particle fixes are partial. No 2.51 game offsets, loader or runtime libraries are required.

## Build and rollback

Use [the installation prerequisites](INSTALL.md) and check out this branch instead of the r138 tag. The following builds the mod-manager ZIP from the included DLL and cooked resources. Set the tool and game paths to their local locations. Use a new output folder.

```powershell
py -3 -B edition/package.py --external-drinks --wk "D:/Tools/WolvenKit.CLI.exe" --game "D:/Games/Cyberpunk 2077" --out "D:/Builds/r139"
```

For a native build follow [the build instructions](INSTALL.md#rebuild-the-native-plugin). This build used Windows x64, MSVC, Rust 1.100.0 and the Windows SDK 10.0.26100.0. The [shader rebuild tool](../tools/asym_tests/edition_250_shaders.py) accepts the original port's shader directory and a new output directory. It checks the stock inputs against [the 2.50 hashes](../tools/asym_tests/edition_250_shaders.json).

Install the ZIP above the original 0.2.8.5 port in MO2. Keep the two external drink packs enabled for an external-texture package. For rollback, disable the test version and restore the complete r138 overlay and saved configuration. Replacing just the DLL would leave 95 shader overrides active.

## Verification

- 500 library tests passed across body, camera, rig, host, XR, settings, GPU, input, engine, CRT and ABI code. Two environment-specific fixtures were skipped. The Direct3D WARP test checks motion-compensated midpoint depth and unwarped real frames.
- 671 isolated renderer tests passed. Their standalone test executable uses non-executable placeholders for missing engine and OpenXR symbols. This checks policy and math independently. The production DLL links without these substitutes.
- 77 interaction tests passed. The syringe joint check passed for both hands in ready and pressed states.
- Alignment coverage includes 24,000 synthetic samples and 8,640 camera-to-rig samples with both calibration presets, three scales, yaw changes, fast steps and recentering. These are simulations.
- The Windows build retains all 2,999 exported names from r138. The 95 built shader files matched a repeat build. All 1,188 resources in three repacked archives matched the r138 public package after extraction.

## Headset checks still needed

1. With an upright avatar, step forward and back quickly, turn in place, lean, crouch and recenter. Check shoulder position and hand reach after each movement. Repeat after climbing and leaving a vehicle.
2. Check a partially consumed drink, a dropped item, a two-hand interaction and a healing item. Confirm the original triggers, haptics and inventory timing.
3. Check frame pacing with frame generation on and off. Compare the same scene with lighting off and on. Check both eyes around fog, bright outdoor transitions, wet surfaces and close UI panels.
4. Exercise settings apply, revert and save, a Ripperdoc visit and a save reload. Check that ordinary damage and healing still change health.
