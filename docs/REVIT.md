# From bimowl to Revit

The way is an IFC file that is **linked**, not opened. Autodesk calls linking "the preferred and
fully supported method"; opening is "not fully supported" and does not follow later changes
([Using IFC Files, 2027](https://help.autodesk.com/cloudhelp/2027/ENU/Revit-Model/files/GUID-C61C2E42-0561-48C9-8459-3EAC10EC8E16.htm)).
Linked elements cannot be edited in Revit, which suits us: the text model stays the
only source (D-002).

**Nothing here was run in Revit.** What follows is from Autodesk's help and from the source of its
importer ([revit-ifc](https://github.com/Autodesk/revit-ifc), read at a4c1b4a, 2026-12-18), which
says itself that much of the import is inside Revit and not in that source.

## What Revit makes of our file
| In the model | In the IFC | In Revit |
| --- | --- | --- |
| level | `IfcBuildingStorey` | level of the same name and height |
| grid axis | `IfcGridAxis` | grid line of the same name |
| wall, door, window | `IfcWall`, `IfcDoor`, `IfcWindow` | walls, doors, windows |
| column | `IfcColumn` with `LoadBearing` | structural column |
| beam | `IfcBeam` | structural framing |
| slab, balcony; slab of the top level | `IfcSlab` FLOOR; ROOF | floor; roof |
| stair, ramp, railing | `IfcStair`, `IfcRamp`, `IfcRailing` | stairs, ramps, railings |
| terrace: wall, guard, steps, drive | `IfcWall` (RETAININGWALL), `IfcRailing`, `IfcStair`, `IfcRamp` in the `IfcSite` | not tried in Revit yet |
| ground, court, street, paving, pool | `IfcGeographicElement` (TERRAIN; STREET, PAVING, POOL) in the `IfcSite` | not tried in Revit yet |
| room, parking bays | `IfcSpace` | generic model, **not a room** |
| gutter; downpipe of a roof | `IfcPipeSegment` (`GUTTER`; `RIGIDSEGMENT`, ObjectType `DOWNPIPE`), one `STORMWATER` system | pipes |
| outlet; overflow of a flat roof | `IfcWasteTerminal` (`ROOFDRAIN`, ObjectType `ROOFDRAIN` or `OVERFLOW`), in the same system | plumbing fixtures |
| duct; pipe; tray | `IfcDuctSegment`; `IfcPipeSegment`; `IfcCableCarrierSegment` | ducts; pipes; cable trays |
| type | `Ifc…Type` | type of the same name |
| material | `IfcMaterial` with the colour of its `look` | material with that colour |

The element id of the model (`L03/wall/1.A-C`) arrives as the parameter `IfcTag`. The importer turns
walls and slabs into shapes, not into Revit's own walls with layers.

`tests/fixtures/ids/revit.ids` and `scripts/revit-check.py` hold these rules for every example in CI:
names Revit takes as they are, no name or GlobalId twice, bearing columns, coloured materials, no
edge under 0.8 mm (Revit's shortest curve).

## A recipe for an agent
1. Design with bimowl (MCP server `bimowl mcp`) until `check` and `test` are clean.
2. `bimowl build <model> -o <folder>/<name>.ifc`, in a folder the Revit computer sees.
3. A person links it once: Insert > Link IFC. No tool of Autodesk's MCP server can do it (below).
4. After a change: build to the same path, then reload the link in Revit (Manage Links). Revit finds
   elements again by GlobalId and grid lines by name, and removes what is gone. Our ids depend on the
   element's name, not on its place (D-011): moving a level changes no id, renaming an element does.
5. Look at tags and dimensions after a reload. Autodesk warns that some changes of geometry break them.

### Autodesk's Revit MCP server beside it
A technical preview for Revit 2027.2 and later, on the same Windows computer, over stdio
([tools](https://help.autodesk.com/view/ADSKMCP/ENU/?guid=revitmcp_tools), read 2026-12-22). It has
`export_ifc` but **no tool that links, opens or reloads an IFC, places walls or runs code**, so a
model cannot be built through it. Useful after the link is there, tools marked experimental:
`create_plan_views`, `create_section_view`, `create_sheet`, `create_schedule`, `tag_elements`. Its
write tools change the Revit file: keep a copy, and let a person approve them. The tools may change
without notice; its terms of use were not found on the pages we could read, so read them first.

## Not known until somebody tries
- Whether every element arrives with the category above, and whether curved, leaning and pitched
  shapes arrive whole.
- Whether tags survive a reload, and whether the MCP tools see elements inside a link at all.
- How doors and windows look: their types carry a material constituent set (Framing, Glazing, Finish with
  the look), frame and panes have shapes only with `--detail high`.
- How walls, floors and pieces look: a type with a `look` carries the property set `Bimowl_Looks` (Look, OutsideLook, InsideLook,
  each a reference to a material with its colour). bimowl reads it back; other tools most likely show the material of the wall.
  Colours the other way, of materials and of bodies in files of other tools, are read by `preview file.ifc`.
