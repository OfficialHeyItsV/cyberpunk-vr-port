# Decisions for the isolated r170 maintenance build

## Protect the 2.50 runtime

Retain the selected source set, exports, loader, pinned dependencies, frame-generation options, simulator protections and item manifests. The checked-in runtime is an independent distribution input. A locally built DLL goes through the explicit packaging override. Do not copy it into the pinned tree or a normal profile.

## Exercise rendering without the game

A render unit test formerly linked game-only OpenXR symbols. Move only image-space gaze smoothing into the existing camera crate and re-export the types from XR. In a host unit test the absence of a live session yields an invalid sample. A test seeds the real follower on one eye and exercises hold, independent fallback and expiry. The production sample age and reader remain unchanged. Validate actual gaze acquisition in a running session.

D3D12 debug setup affects the process. Share the existing test bench lock and enable the debug layer once, before the first software device. Keep the guard through resource destruction. Never use a production mutex for this test constraint. A host test pass has no bearing on physical GPU timing.

## Keep ownership explicit

- A valid exit rearms shoulder feedback. A missing sample retains only the cue identity for an eligible, unchanged item. A blocked input path or release clears it. A release without a current pose never stows.
- The time system may update while a finisher query runs. Refresh at the existing cadence and compare both target and start time before applying a result. Ignore invalid rates. Do not hold the finisher lock during that query or the subsequent time-system write.
- The private Hybrid developer shortcut had no remaining callers or native exports. Its state could only be set by that shortcut. Retain the actual Hybrid implementation and the disabled setting.
- Read frame-generation settings by value within Rust. The C ABI still accepts the original output pointer. Its Rust declaration requires the caller to uphold the documented memory contract.
- The magazine pose lookup generated an unused joint vector. The debug string, palm diagnostic and local gap were also write-only. Keep the actual palm and take-distance gates. Removing this work does not establish a frame-time improvement.

## Evidence required before further changes

| Concern | Evidence to obtain | Stop condition |
|---|---|---|
| S1 spawn registration and detach | Record register, callback, unregister and detach for the same entity generation across load and cancellation. Determine whether engine registration re-enters the listener. | Do not call back into a detached world or issue a second unregister without a proven ownership rule. |
| S2 other finisher callbacks | Trace lock occupancy, callback order, interrupts and deferred impulse timing across both frame modes. | Avoid changing hit order, time restoration or force timing based on static inspection alone. |
| S3 mirror retirement and contact storage | Profile idle wakeups, queue depth, allocation counts and GPU completion on repeated sessions. | Do not add pooling, adjust wait intervals or change synchronization without evidence. |
| C8 old harnesses | Identify the build that owns each symbol, compare layout and negative controls, then test the actual implementation. | Do not add permissive link flags, erase missing assertions or execute incompatible address probes. |
| C9 remaining update loops | Characterize edge ordering and state ownership before moving each branch. | Stop if the work changes input priority, snapshot lifetime or callback order. |
