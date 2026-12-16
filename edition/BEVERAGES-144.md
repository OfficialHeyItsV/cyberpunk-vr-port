# r144 for Cyberpunk 2077 2.50

This test build includes [r143's katana and reaction changes](CONTACT-143.md). It also replaces the beverage assets that previously relied on Classic Drinks and Improved Bottles and Tableware. Neither drink mod is required to build or play r144. The published r138 download retains its original requirements.

## Install

Use the 0.2.8.5 VR port on PC game version 2.50. Keep the 2.50-compatible RED4ext, redscript, Cyber Engine Tweaks, Codeware, ArchiveXL and TweakXL dependencies. In MO2 back up the previous patch and install `CyberpunkVR-2.50-r144-MO2.zip` as a separate mod above the base port in file priority. Disable the previous patch. Merging can leave a stale `vr_drink_maps.archive`. Restore the previous mod to roll back.

Build from the `cyberpunk-2.50` branch with [these instructions](README.md). The package contains the game overlay. It needs the base port and the player's own game. The artist tools are optional.

## Beverage assets

The [38 item list](beverages/items.json) covers 21 cans, three takeaway cups, eleven bottles and three cocktail glasses. Sain Ruisseau retains its custom body and nozzle and receives a new print. ChroManticore Ultraviolet already had an independent body and wrap.

* The new Blender geometry includes the actual opening in each can lid and separate raised and sealed tabs. The mouth and front print share the same axis. ChroManticore uses separate silver ends and printed panels.
* New bottle profiles have a rolled lip, inner neck and hollow mouth. The cocktail glass shapes have a separate inner surface. Existing VR caps, garnishes, hand poses, interactions and sip states carry over.
* The 32 original 2048 × 2048 prints use vector art. Their cooked textures use BC1 with a 12-level mip chain. The old 39 maps, 32 materials and four glass materials have been retired.
* Every integrated liquid mesh uses the replacement vessel. The existing 50-direction mask layout and three sip levels remain compatible. Lidded coffee cups share one fill. Sain Ruisseau keeps its existing cavity.

## Offline verification

The package was built without the two beverage mods. Unpacking all six item archives verified 1,709 resources against the build manifest. All 951 referenced depot paths resolved through the packaged assets or retail game archives. The archive check covers the active profile at test time.

The geometry tests checked 191 mesh resources and 5,250 regenerated liquid poses. The maximum volume error was below 0.003 percentage points of vessel capacity. The smallest modeled clearance to the exterior was 0.568 mm before quantization. The WebGL review exercised 269 stage and hand combinations. The reviewer approximates REDengine lighting, transparency and animation.

Run `py -3 -B edition/tests/swipes.py` with Rust on PATH for the controller and reaction replay. The test uses the production motion history, sweep, force and flinch functions, with a mock scene, rig and engine callbacks. The range includes game rates from 15 to 240 Hz for the geometric sweep and 30 to 360 Hz for the full input replay. The latter runs at three time scales and one, two or four presentations per sample. It checks recoil direction, magnitude, body region, occupied hands and release on ragdoll.

Live headset verification remains open. Check both grip directions, high-speed returns, slow motion, actual frame generation, glass under different lighting, each can opening and cap removal, and the transition from local recoil to normal physics.
