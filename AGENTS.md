See `CONTRIBUTING.md` for repository layout, `cargo xtask` build entrypoints, and test/benchmark harnesses.

# Engineering standards

- Understand the architecture and search for existing behavior, helpers and state first. Fix root causes. Prefer the simplest correct, maintainable design, cohesive modules and one source of truth per behavior.
- Follow project conventions and idiomatic Rust/C++. Preserve public interfaces unless a change is justified. Avoid speculative abstractions, premature generalization and unnecessary settings. Remove superseded paths once proven safe. Explain non-obvious decisions, invariants, constants and delays in comments.
- Treat rendering, tracking, physics and input as frame-critical. Avoid unnecessary per-frame allocations, clones, locks, logging and expensive lookups. Keep behavior frame-rate independent. Require measurements for performance claims and preserve correctness.
- Define state ownership, initialization, cancellation and cleanup. Handle tracking loss, interruptions and unexpected transitions. Document unsafe code's safety invariants and validate FFI and engine assumptions. Never silently suppress errors, warnings or test failures.
- Where feasible, reproduce bugs with a failing regression test before fixing them. Test new behavior and edge cases. Run relevant formatting, lint, build and test checks. Separate existing failures from regressions. Never weaken tests to pass.
- Keep changes focused and independently reversible. Avoid unrelated refactoring and formatting churn. Record significant unrelated debt separately. Require concrete benefits for dependencies and explicit justification for changes to pinned toolchains or compatibility requirements.

# Mandatory final review

Inspect the final diff, answer each question and correct issues before finishing.

1. Did I duplicate existing functionality?
2. Did I add unnecessary complexity or abstraction?
3. Did I leave obsolete code or temporary diagnostics?
4. Did I create another source of truth?
5. Could performance regress?
6. Are initialization, interruption and cleanup correct?
7. Could another feature break?
8. Have I tested the behavior adequately?
9. Is there a simpler, equally correct solution?
10. Could another experienced engineer understand and maintain this?

Summarize changes, validation, remaining risks and manual checks concisely. Distinguish automated tests, simulator runs and physical headset testing. Keep successes brief and explain failures.

# VR live validation

- A normal `launch_game` call only opens the launcher or executable. It is not the save autostart path.
- For an owned autostart, stop any existing `Cyberpunk2077.exe`, make the OpenXR Simulator active with `register-runtime.ps1` using the absolute `openxr_simulator.dll`, then run `py -3.13 -B tools/quickboot_tests/launch_to_save.py --timeout 300 --save <save> --simulator <absolute openxr_simulator.dll>`.
- QuickBoot clicks `Start Game`, waits for native loading readiness, loads the latest save or the named save, confirms the loading screen through the simulator and reports `world_ready` with fresh HUD frames.
- Scope validation uses automatic weapon sights. Do not treat trigger input as aiming and do not fire into the test scene. Equip one test weapon at a time, keep the input neutral, and solve that weapon's own hand position and orientation so its scope sits at the right eye. Weapon heights, scope relief and mounts differ between profiles, so never reuse one eye position for another sight. After alignment, move the simulator HMD a small amount left and right and compare the reticle with the eye line.
- Capture the actual stereo result through `from simxr import Sim` and `Sim.shot(path, eyes='both', eye_size=0, fmt='jpg')`. `screenshot.bmp` and `capture_preview.py` are mirror or window diagnostics and are not the primary scope evidence.
- A current shader validation album must never reuse pre-change eye captures. Store the current DLL/run identity with the images and leave a profile unverified when its weapon or attachment cannot be installed in the live fixture.
- Restore simulator pose and controller bytes after every capture, release all inputs, and close the owned game before switching or deploying.

