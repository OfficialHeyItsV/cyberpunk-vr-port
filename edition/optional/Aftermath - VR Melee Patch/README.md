# Aftermath melee compatibility

This optional MO2 override keeps Aftermath 1.0.1 from spawning loose organs for melee hits. It preserves the mod's existing drops of personal items, firearm effects and explosion effects. It does not change GoreRunner or disable the game's normal blade cuts.

## Build locally

Run the following from this folder in PowerShell with Python installed. Change `$mods` to the MO2 instance's mods folder.

```powershell
$mods = 'D:\MO2\mods'
py -3 build.py "$mods\Aftermath - Interactive Gore and Remains 1.0.1" "$mods\Aftermath - VR Melee Patch"
```

Enable **Aftermath - VR Melee Patch** with higher file priority than **Aftermath - Interactive Gore and Remains 1.0.1**. In MO2's Data tab the patch should provide `r6/scripts/Aftermath/AftermathSystem.reds`. Check any additional conflicts on that file.

The generator verifies the source hash and refuses to overwrite a file. Disable this override before upgrading or removing Aftermath. A newer version needs a fresh compatibility check. To undo the change, disable this override and restart the game. Keep the generated script local.
