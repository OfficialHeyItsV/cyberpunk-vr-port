# Maintaining the 2.50 edition

Start with [CONTRIBUTING.md](CONTRIBUTING.md) for build commands and [TESTING.md](TESTING.md) for what each check establishes. The selected CMake target and feature set determine which implementation runs. The 2.50 Release target enables `CVR_RUST_VRIK` and links the Rust plugin with its C++ boundary layer. Many C++ implementations remain useful as references or for stand-alone tests.

## Follow the state

| Owner under rust/crates | Responsibility and boundary |
|---|---|
| cvr-loader and cvr-ffi/plugin.rs | Load and unload the plugin. Check CMake source selection, script_hooks.rs, native exports and ASM thunks before removing an entry point. |
| red4ext-abi, cvr-engine, cvr-host, cvr-ffi/script_call.rs | Runtime addresses, typed engine calls, platform services and object lifetimes. An address check does not establish object lifetime. Keep raw pointers scoped to the documented engine callback. |
| cvr-xr and cvr-render/xr_manager_* | Runtime session, spaces and thread shutdown. Wait completion is the ownership boundary. Retain live dependencies if a worker has not stopped. |
| cvr-gpu and cvr-render | D3D12 resources, stereo passes, frame generation, HUD and mirror. Track asynchronous reuse through the owning fence. The WARP bench is test-only. |
| cvr-camera, cvr-body, cvr-input and cvr-physhands | Camera transforms, gaze smoothing, motion and controller policy, contact geometry. XR supplies samples. Render maintains independent eye followers. |
| cvr-rig/vrik | The input merge owns button routing. A fresh solve latches one pose and advances recoil once. Presentation and repeated graph passes must not advance gameplay. |
| cvr-ffi/mechanics | Gameplay state. The consume module owns held instances and shoulder feedback. The reload state owns magazine contact. Blade Protocol owns movement. Finishers own the active execution and time override. |
| cvr-ffi/spawn_system.rs | Entity IDs, spawn callbacks and registry handles. Detach drains stored ownership. Review callbacks that cross engine calls before changing lock boundaries. |
| cvr-settings and edition | Settings, edition overrides, archive inputs and packaging. Source defaults and a user's saved settings have different lifetimes. |

## Check reachability

1. Inspect CMake filters, Cargo features, build scripts and generated binding inputs. Check the actual Release objects.
2. Search `rust/exported-data.txt`, `rust/exported-functions.txt`, REDscript, Lua, native hooks and consumers outside Rust. Check the names registered at runtime.
3. Check the edition manifests and package output. A file under `mods` can belong to a reference configuration. The packaged plugin uses only the selected archive and script set.
4. Keep generated bindings, compiled shaders and third-party sources separate from authored logic. Change an upstream input or generator only after verifying expected outputs and compatibility.

See [DECISIONS.md](DECISIONS.md) for current boundaries and [TECH_DEBT.md](TECH_DEBT.md) for open work.
