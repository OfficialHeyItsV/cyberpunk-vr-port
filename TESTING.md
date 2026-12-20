# 2.50 maintenance checks

The source baseline is `e76db1b8`. Keep test data, private binaries, logs and backups outside this tree. Local evidence for this pass is in the `stabilize170` folder under QA audits. Earlier health170 and maint170 results are comparisons only.

## Host tests

Use the repository toolchain and an x64 MSVC developer environment with the configured SDK and DXC. Run the following from `rust` with the prepared dependency cache.

```powershell
cargo test --locked --workspace --no-fail-fast -- --test-threads=1
cargo test --locked -p cvr-render --lib
cargo test --locked -p cvr-ffi --features plugin,vrik --lib -- --test-threads=1
cargo clippy --locked --workspace --all-targets --keep-going
cargo fmt --all -- --check
```

- A test executable must actually run. The FFI crate has an existing MSVC allowance for unresolved game symbols in its logic tests. Never use this as evidence for plugin linkage. Require the Release link and a guarded game startup.
- For the ignored address library test, set `CVR_INPUT_GAME` to the 2.50 game root and run `cargo test --locked -p red4ext-abi --lib -- --ignored real_library`.
- For the ignored XML comparison use a **private** fixture. Set `CVR_INPUT_GAME` to that copy, `CVR_INPUT_REFERENCE` to the folder containing the known merged XML pair, and `CVR_INPUT_BINDING_COUNT` to the independent reference count. The current local fixture has 18. Run `cargo test --locked -p cvr-settings --lib -- --ignored the_game_files_merge_byte_for_byte`. This test writes two comparison files.
- From the repository root, run `py -3.12 -B edition/test_package.py` and the edition harnesses in `edition/tests`. The exercise harness compiles the production handlers with a game double. Verify the exact number of unique records, both hands and negative controls. Keep malformed inputs and stale callbacks in the test set.
- Stand-alone CMake projects under `tools` span multiple generations of the port. Confirm that the target owns the relevant implementation. Keep registration, compilation, execution and pass counts separate. Preserve executable image checks. Never force an incompatible probe through its preflight.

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
