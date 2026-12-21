# 2.50 maintenance checks

Keep test data, private binaries, logs and backups outside this tree. The r174 comparison uses r173 (`ea6fbf98`) and the local `maint174` audit folder. The r173 results remain in `maint173`. The earlier `stabilize170` results used `e76db1b8`.

## Host tests

Use the repository toolchain and an x64 MSVC developer environment with the configured SDK and DXC. Run the following from `rust` with the prepared dependency cache.

```powershell
cargo test --locked --workspace --no-fail-fast -- --test-threads=1
cargo test --locked -p cvr-render --lib
cargo test --locked -p cvr-ffi --features plugin,vrik --lib -- --test-threads=1
cargo clippy --locked --workspace --all-targets --keep-going
cargo clippy --locked -p cvr-ffi --features plugin,vrik --lib --keep-going
cargo fmt --all -- --check
```

- A test executable must actually run. The FFI crate has an existing MSVC allowance for unresolved game symbols in its logic tests. Never use this as evidence for plugin linkage. Require the Release link and a guarded game startup.
- For the ignored address library test, set `CVR_INPUT_GAME` to the 2.50 game root and run `cargo test --locked -p red4ext-abi --lib -- --ignored real_library`.
- For the ignored XML comparison use a **private** fixture. Set `CVR_INPUT_GAME` to that copy, `CVR_INPUT_REFERENCE` to the folder containing the known merged XML pair, and `CVR_INPUT_BINDING_COUNT` to the independent reference count. The current local fixture has 18. Run `cargo test --locked -p cvr-settings --lib -- --ignored the_game_files_merge_byte_for_byte`. This test writes two comparison files.
- From the repository root, run `py -3.12 -B edition/test_package.py` and the edition harnesses in `edition/tests`. The exercise harness compiles the production handlers with a game double. Verify the exact number of unique records, both hands and negative controls. Keep malformed inputs and stale callbacks in the test set.
- Stand-alone CMake projects under `tools` span multiple generations of the port. Confirm that the target owns the relevant implementation. Keep registration, compilation, execution and pass counts separate. Preserve executable image checks. Never force an incompatible probe through its preflight.

## r174 regression checks

- Run the swipe harness before game testing. A rejected contact may recover on the way out of the same cut. A prior hit, cancellation, expired contact, passive touch or unrelated target must never earn a bonus hit. Score intentional misses separately.
- Disable the in-game VR menu and press both stick buttons. Confirm the game still receives input. Turn the menu back on and check that holding the buttons summons it once. Close settings with buttons held and verify input resumes only at neutral.
- Run the room-scale, driving and weapon rig suites alongside the active Rust tests. These C++ paths are references. Verify low crouches, invalid tracking, camera changes and a failed channel update followed by a successful one.
- Configure and build both `tools/photo_capture_tests` and `tools/story_attention_tests` with x64 MSVC. Run CTest in Release mode. The same register probes now test the MASM reference and the actual Rust assembly. The story probe matches the 2.50 replay at RVA 0x2F262D. Keep the separate pose and swimming image checks intact.
- In GPU comparisons, hash all logical rows including the last one. Exercise the edge of a crop touching the eye boundary as well as its interior. Confirm both timer expiry and manual release of a graphics probe.
- For a time-skip comparison use the menu, record the in-game clock, compare equal-length windows before and after, and sample handle counts and memory. Report frame generation modes separately. Never infer a long-session leak or an FPS improvement from a pair of short runs.

## Fixture versions

- The Windows animation lookup test runs in the plugin suite. It allocates its own pages and checks valid, inaccessible, guarded and wrong-type candidates using the Rust lookup. Only the type provider is a double. Low scene addresses are supported. Heap candidates must meet the platform floor. Exercise Wine separately.
- Run `py -3.12 -B tools/hand_tests/support_points_test.py` from the root. The 0.2.8.5 base has 68 primary holds, 31 fore-end positions, 21 magazines and six katana offsets. Firearm finger rotations vary by position. An older 0.2.4 set generated 64 fore-end and 18 trigger positions.
- For `tools/vrik_tests/test_player_weapon_balance.py`, pass `--cli` with the redscript 0.5.32 CLI and `--bundle` with the original 2.50 script bundle. The fixture copies the shared left-hand declarations. The test must complete the compile and inspect the decompiled methods.
- `tools/hand_tests/world_stop_test.lua` exercises the 0.2.4 Lua solver. The 0.2.5 migration removed that block. Preserve the failure against later scripts until the actual physics owner has equivalent coverage. Never count a run on historical Lua as a current collision test.

## Release and archive validation

Use [the documented build](CONTRIBUTING.md) in a separate tree. Run the edition packager with a fresh output directory, the approved source archives and an explicit local `--dll`. Check the version, DLL privacy scan, ZIP integrity, names, loader, runtime manifest and unexpected file list. When an archive hash changes, compare the unpacked names, count and bytes. Keep the private QA overlay and distributable package inventories separate.

## Protected simulator

Follow [the simulator rules](AGENTS.md). Use only the disposable profile with its local saves, local settings and isolated runtime. Refuse concurrent sessions. Protect user saves and snapshot both profiles, configuration, patch files and fixtures before starting. Confirm the loaded plugin digest, mod manager DLL, selected runtime and stable stereo HUD before sending input.

Pair identical cases with frame generation off and on. Keep missed hits, partial runs, skipped conditions and retries visible. Record frame intervals and memory samples for the same scenario boundaries. A rendered frame and a successful gesture are different observations. Inspect actual contact counts, controller pulses, state transitions and inventory changes.

Release all input and restore the simulator pose. Close the owned game before restoring files. Verify save hashes, protection status, active profile, configuration and both patch manifests on exit. A failed cleanup blocks the next session.

## Manual acceptance

- Use a headset to check real binocular alignment, dominant hand, trigger feel, physical controller buzz and tracking dropout recovery.
- Verify room-scale movement through a finisher and a ledge transition. Check wall contact from both sides, changing hand distance and post-kick jump.
- Confirm that a real fast sword movement hits and a tracking teleport does not. Try both time implants. Check parry, execution interrupts, heat, implant visual restoration and the free hand with a healing device.
- Exercise item handoff, first use, drops and pickup. Check every food and drink family in stereo for near-field clipping, open lids, liquid visibility and remaining portions.
- Test a long play session with and without frame generation. Include a time skip, shop, vehicle, camera hacking, overlays, weapon wheel and return to play. Observe physical runtime reprojection and comfort.
