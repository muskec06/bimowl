# From bimowl to a renderer

`bimowl build <model> --glb model.glb` writes one file for all of them (glTF 2.0 binary).

| Program | Takes `.glb` | Source |
| --- | --- | --- |
| Twinmotion | yes, meshes and materials | [Overview of geometry](https://dev.epicgames.com/documentation/en-us/twinmotion/overview-of-geometry-in-twinmotion) |
| D5 Render | yes, direct import | [How to import model files](https://docs.d5render.com/model/how-to-import-model-files-into-d5-render) |
| Lumion | yes, from Lumion 2024 | [Can Lumion import glTF](https://support.lumion.com/hc/en-us/articles/13084962647964-Can-Lumion-Import-the-glTF-3d-model-file-format) |
| Blender | yes; `bimowl render` does it for you | tried here with Blender 4.5 |

Only Blender was tried by us. The other lines are what the makers say (read on 2026-12-22); no
file of bimowl was opened there yet. Some older Lumion pages prefer FBX, a closed format that
bimowl does not write.

## What is in the file
- Metres, Y up, the project's own zero.
- A tree: storey (`L03`), kind (`L03/window`), element (`L03/window/2.A-B`). Hide a storey or pick
  all its windows by one node. `site` holds the ground, streets and neighbours, `site/trees` plain
  trees to put better ones in place of.
- One material per look or material word of the model (`render`, `glass`, `concrete`), so that it is
  swapped once for the whole building. Frames and panes have their own. `other` is what no type gives
  a material: stairs and ramps. Give a type its own `look` when you want to swap it alone.
- Texture coordinates in metres: an image set to 1 m is 1 m everywhere. Each element starts its
  image anew, so a pattern does not run on from one wall to the next.
- No lights, no cameras, no images. Cameras of `shot` lines are used by `bimowl render` only.

## After a change of the model
Write the file again under the same name and reload it in the renderer. Element and material names
stay the same as long as the model's do; whether a program keeps your swapped materials is up to it.
