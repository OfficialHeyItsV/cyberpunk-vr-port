# Beverage authoring tools

The [main packager](../package.py) uses the cooked assets directly. This optional artist workflow recreates the artwork and geometry in a separate workspace. It uses the committed VR resources as templates for the attachment slots, existing decorations and game metadata.

Use Windows, Python 3.12, Blender 5.2 and WolvenKit CLI 9.1.1. The scripts use Impact, Arial and Arial Bold or Italic from the local Windows fonts directory. Install Pillow, NumPy, SciPy, manifold3d, fonttools and resvg-py in an isolated Python environment. Run from the repository root.

```powershell
py -3 -B edition/beverages/rebuild.py --wk "D:/Tools/WolvenKit.CLI.exe" --blender "D:/Blender/blender.exe" --out "D:/Builds/VR-Beverages"
```

Use a new, short output path. The command leaves the installed game and the repository unchanged.

- `artwork.py` draws each print from paths and typography. `vessels.py` generates the Blender study and exports the replacement sections.
- `fluid.py` and `vol.py` use the game's tracked up vectors and the sip fractions from the edition catalog. Each shape is cut to a target volume with a separate surface normal.
- `assemble.py` and `surface.py` write chunk streams and assign materials. WolvenKit turns them into game files and reads them back for `audit.py`.
- `VR-Beverages.blend` is an editing study of the new vessel geometry. The game uses the assembled meshes, which include the retained accessories. The regenerated files are in `baked-models` and `bc`. The generated files are for review. The packager continues to use the committed resources until they and the manifests are explicitly updated.

WolvenKit builds may differ at the byte level. Compare the decoded geometry, slot masks, volume checks and texture content. Keep the matching mesh, liquid and material revisions together.
