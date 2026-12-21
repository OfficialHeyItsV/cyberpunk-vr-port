# Engineering stabilization · 2.50

The r174 review compares the isolated build against r173 (`ea6fbf98`). See [the r174 checklist](#r174-checklist) for the current status. Earlier entries below record the original r170 maintenance pass at `e76db1b8` and its original deployment restrictions.

Status uses [x] for verified work, [ ] for open work. Evidence paths are relative to the local validation folder described in TESTING.md. Recheck after changing an owner or a platform assumption.

## 1. Test integrity

- [x] Record the starting source, uncommitted changes, binary hashes and prior red checks. The initial audit identified missing native owners, stale C++ fixtures, seven Python and six Lua failures.
- [x] C8 · Restored default render test linkage by separating gaze policy from XR sampling. The strict workspace now runs the render suite. Optional rig engine linkage still needs a native host.
- [x] S4 · First linked run exposed 17 D3D12 WARP failures. Shared bench guard enabled debug once before device creation. All 707 passed serially and in parallel (workspace1.log, render2.log, render3.log).
- [x] C8 · Reproduced the available native and script baselines. Fixed dependency paths for the existing SDK, refreshed supported script fixtures, and verified the Reflex On preset against the 2.50 migration and six negative controls. Updated the command recording fixture to the audited 2.50 contract. No settings or runtime address changes.
- [x] Verified the pinned 2.50 Release DLL link, workspace (1,310 passed, two opt-in tests separately passed), plugin configuration (189 passed), 97 isolated item checks and seven package checks.
- [x] Rebuilt the private ZIP and compared its 552 entries to the prior packaged build. The DLL changed. The five repacked archives have matching contents across 3,268 unpacked resources. See archives.json and package-manifest.json.
- [ ] Clippy still reports 143 workspace errors and 197 with the plugin feature set. The sets overlap. No diagnostic starts on a new line of code in this pass. Formatting flags the same 1,067 files as the baseline. Keep pointer and aliasing changes isolated and avoid blanket suppression.

## 2. Confirmed debt

- [x] Inherited M1–M6 fixes cover C1–C7, part of C8, C10 and the S4 WARP test ordering issue. Retain their regression checks.
- [x] Removed the unreferenced Hybrid developer override and the stale Lua hand callback after checking registration and reproducing the fallback failure. Keep Hybrid disabled.
- [x] Shoulder tracking loss. First 96 tests passed, new case failed with two pulses, then all 97 passed including both hands. A missing pose never authorizes stow. Simulator re-entry remains a separate check.
- [x] S1/S2 review. Leave registration and detach ordering unchanged pending engine lifetime evidence. Preserve the two-part execution identity check around time queries. No additional synchronization or registry calls. See DECISIONS.md.

## 3. Architecture

- [x] C9 · First extractions. Bounded controller sample decoding, tracked hand pose identity, magazine reach geometry, execution rate refresh, gaze following, and shoulder cue lifetime. Removed unused per-frame diagnostic construction after checking readers. No change to loader or simulator policy.
- [ ] C9 · Further split input, fresh solve, magazine state and settings parsing only after order-sensitive coverage. Do not move engine state across threads.

## 4. Performance

- [x] First matched workload against archived r170 runs with frame generation off and on. Frame times and resource snapshots in metrics.json. The first isolated FG-on pair showed five gaps over 50 ms. No performance claim or S3 change.
- [x] Fresh r170 and candidate comparison complete. The long FG-on intervals and initial FG-off misses did not recur in the matched replay. Review PERFORMANCE.md for counts, timing, resource samples and limits.

## 5. Regression coverage

- [x] Simulator catalog. All 169 unique records passed in each frame-generation mode on the first sweep. This tests interaction and progression. It cannot certify appearance or fit.
- [x] First extended suite. All 179 checks passed with generated frames. Without them 176 passed, and three checks in the same implant-expiry sequence failed. The initial snapshot lacked the required active implant. Retain the first result and rerun the full sequence.
- [x] The full expiry rerun passed 179/179. The fresh ZIP passed selector, return wheel, drinks, swap, injector and the draw sweep in both modes. Stereo fixture checks covered twelve optic mounts per mode. See STEREO.html.
- [x] Both free-hand healing confirmations passed. The first burst setup recorded its home position after movement. Repeated the tests at fresh spawn with the guard intact.
- [x] All 48 protected sessions finished. Both extra runs began at the saved reference position. Across the two modes 72/72 reserved-target burst hits landed. Tire hits and wheel return were recorded. Initial failures remain in the ledger. Left-handed mode remains restricted to FG off. See TESTING.md for physical acceptance.
- [x] Six restoration checks verified the lab and the normal patch, settings and mod order. Restored the disposable debugger cache to its previous binary pair. No development build remains active.
- [ ] Keep sparse katana contacts, one short Tanto miss, Mantis swing starts and haptic matching open pending direct evidence. See the game validation report.

## 6. Maintenance

- [x] Added ARCHITECTURE.md, TESTING.md, PERFORMANCE.md and DECISIONS.md. Checked the source diff and reviewed the ten engineering questions. The detailed reports and initial failures stay in the private validation folder.
- [x] All 64 standalone native projects configured. Of 1,201 registered cases, 635 passed, 17 failed, three were blocked by prerequisites and 546 had no runnable command. All 263 runnable single-pass cases passed together on rerun. One GPU timeout case was intermittent.
- [ ] Native blockers remain. 28 projects do not build fully, including 15 with link errors. Sixteen failed names reproduce on the earlier clean baseline. The pose reference guard rejects the available image. Preserve the exclusion until an exact supported fixture is available.
- [ ] Four Python fixtures (grip API, support points, old owner lookup, weapon balance) and the Lua world-stop fixture remain red. Check ownership and data provenance before changing expectations.
- [ ] Headset acceptance and longer frame-time sampling remain open. See TESTING.md. Keep hands-on and simulator conclusions separate.

## r173 checklist

- [x] **World changes and finishers.** Tag spawn callbacks with the originating world before an ID can be reused. Check the delayed callback against an ID reused after detach. Move selected engine calls outside the finisher lock and preserve the two-tick impulse delay and FIFO order. Reuse contact storage in the common case. Preserve contacts queued during callbacks.
- [x] **Room movement.** Reproduced displacement after a long frame and after pausing against a wall. Protected both cases. Corrected the movement ABI in the native test and fallback. Rust and C++ movement traces now agree.
- [x] **Melee.** Validate real controller samples around a fast return stroke, including callbacks that arrive before the endpoint. Keep off-axis, tracking discontinuity and missing-sample controls. Review simultaneous Mantis pulses separately from sustained contact.
- [x] **Rendering.** Claim completed replay state before reading. Narrow mutable access to the reservation in the affected owners. Document selected Rust pointer contracts without changing the native calling convention.
- [x] **Maintenance.** Separate vehicle settings parsing, scanner button routing, magazine claims and body offsets. Keep their existing state owners. No new configuration, loader changes or runtime dependencies.
- [x] **Test infrastructure.** Correct grip, Windows lookup, optics, weapon-cycle, overlay and startup fixtures. Restore capture identity test coverage. Check the shipped DLL against the packaged copy.
- [ ] **Session lifecycle.** The world tag guards callbacks across detach. Verify engine registration re-entry and unusual cancellation order before changing registration or unregistering more aggressively.
- [ ] **Contact and performance.** Investigate remaining intermittent contacts with simultaneous controller, hit-shape and effect data. Keep geometry checks intact. Measure longer hardware sessions and GPU completion before changing mirror retirement or pacing.
- [ ] **Tooling.** Clippy errors fell from 143 to 83 in the workspace and 197 to 93 in the plugin configuration. The counts overlap. Review pointer contracts at both ends before changing more signatures. Release Rust warnings fell from 66 to 65. The same 1,067 files fail formatting. Standalone engine-enabled rig tests still need a host for 786 external symbols.
- [ ] **Native fixtures.** 39 of 64 projects built fully. Of 1,201 registered cases, 664 passed, 14 failed, three were blocked by prerequisites and 520 lacked a runnable command. All 14 failures were also present in the earlier stabilization run. Retain the guards for incompatible binaries. Investigate camera and policy parity, floor reach, weapon rig, driving, launcher, story callback, sharpening, sRGB and foveation separately.
- [ ] **Remaining validation.** All 169 selected Python drivers exited successfully, with three cases skipped for missing shader evidence. Nineteen of 20 Lua fixtures passed on current code. The legacy world-stop fixture passes only with its original solver. Retain manual acceptance in [TESTING.md](TESTING.md#manual-acceptance).

## r174 checklist

Comparison with r173. The C++ reference paths and the shipping Rust paths have separate tests. Check [TESTING.md](TESTING.md) for the scope of the harnesses.

- [x] **Fast contact.** Recover an unclaimed glancing slash when it leaves the original target. Test a late rejection, successful delivery, stale contact, cancellation and deliberate air swings. Keep physical reach and tracking discontinuity checks.
- [x] **Hands and controls.** Account for each elapsed interval once in physical hand blending. Distinguish in-game menu input from settings-panel release when the interface is disabled. Match the room-scale, driving and weapon-channel references to their active counterparts.
- [x] **Lifecycle.** Release the state lock before listener registration can call back into the port. Test a duplicate request, cancellation, registration failure and world replacement. Wake the GPU diagnostic timer after early release. Validate capture-size hook flags and register preservation on both implementations.
- [x] **Graphics references.** Compare complete logical rows, retain the outer eye edge in the foveated reference, and align sharpening and sRGB test coverage. These comparisons establish behavior on the fixtures only.
- [x] **Tooling.** Both Clippy invocations finish without errors. The previous 83 and 93 overlapped. Warnings remain, including diagnostics in files the previous runs did not reach. The release still reports 65 warnings and the same 1,067 files need formatting. Avoid a mass rewrite.
- [x] **Standalone coverage.** 43 of 64 native projects built fully, up from 39. Of 1,203 registered cases, 730 passed, three failed, three lacked prerequisites and 467 lacked a runnable command. The previous 14 failures fell to three. Repairing overlay linkage exposed a further failure that was reproduced and fixed.
- [ ] **Tooling backlog.** Supply a real host for the engine-enabled rig tests and split obsolete C++ fixtures from testable Rust policies. The old launcher size-selector test fails. The pose and swimming image checks reject the local 2.50 image. Re-establish their version-specific contracts before executing those probes. Preserve the checks. Recover missing original shader evidence and cover the full former Lua hand solver in its active owner.
- [ ] **On hardware.** Validate real left-handed frame generation, long sessions, real controller feedback, water and wall contacts, close-up alignment, save thumbnails and physical motion after a time skip. Measure GPU completion and representative frame-time distributions before deciding whether to change resource retirement or pacing.
