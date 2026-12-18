# VR sights compatibility for Clear Screens

This is an optional MO2 patch for Clear Screens 1.1.1 and Cyberpunk 2077 2.50. Only use it in the VR profile that has Clear Screens enabled. Everyone else can skip it.

Install the ZIP as a **separate mod** in MO2. Place it after Clear Screens in the left pane. Let the patch win the conflict on red4ext/plugins/ClearScreens/ClearScreensExposureMask.dll. Never merge it with Clear Screens or extract it over a game directory. To restore the original behavior, disable this entry.

The included DLL is a small, separately built RED4ext plugin. It uses the same virtual filename to keep the competing exposure mask out of VR, announces that choice in the log and registers no shader replacements. Clear Screens still supplies its own screen meshes and scripts. Some bright screens may lose the extra exposure correction. The patch does not include any Clear Screens code, assets or settings. No VR port files are required to build it.

After launch, the RED4ext log should list “VR Sights - Clear Screens compatibility”. If the original ClearScreens mask loaded too, check the conflict winner and the Overwrite folder. Recheck after updates to Clear Screens.

## Rebuilding

Use Visual Studio with the x64 C++ compiler, CMake and RED4ext.SDK for 2.50. Run these commands in the source directory.

    cmake -S . -B build -A x64 -DSDK="path/to/red4ext-sdk"
    cmake --build build --config Release

The Release directory contains the DLL. Package it at the path given above. Include the SDK license.
