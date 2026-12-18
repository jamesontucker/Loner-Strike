# Map editor parity: Hammer 3.5, J.A.C.K., TrenchBroom

P5, 2026-11-13. Checked in the code on branch `tools` (paths are under `app/ui/src/views/tools/editor/`
and `app/src-tauri/src/`), not from memory. **Have** = works like the others or better. **Partial** = some of
it. **Missing** = not there. Value = how much mappers would feel it (H/M/L). Effort = S (a day or less),
M (a few days), L (a week or more).

| Feature | Hammer 3.5 / J.A.C.K. / TrenchBroom | Loner-Strike now | Status | Value | Effort |
|---|---|---|---|---|---|
| Pointfile / leak tracing | Load .pts/.lin, draw the line, step along it | `tools/compile.rs` reads the `.lin` after a leaking compile; `LeakLine.tsx` draws it through walls in every pane (3D and 2D); the Compile panel shows Show/Hide and "go to each end" buttons on the leak problem | Partial: no fly-along camera, no "brush near the hole", the line only shows from the Compile panel's problem row | H | S-M |
| Face edit sheet / UV | Hammer's Face Edit dialog: shift, scale, rotation, justify, fit, world/face align, treat as one; Alt+right-click applies texture with alignment | `FaceSheet.tsx`: shift, scale, rotation fields, nudge buttons, justify, fit with repeats, world/face align, treat as one, texture lock, recent textures; drag handles on the face in 3D; eyedropper in the paint tool (`EditorScene.tsx` "the eyedropper"); now also the face facts (which brush, facing, world or face aligned) | Partial: no Align to view, no Alt+right-click "apply texture and alignment" | H | S |
| Primitives | Block, wedge, cylinder, spike, sphere, arch, torus (J.A.C.K.) with dialogs | `editor/shapes.rs` + Shape tool: cylinder (sides), wedge, spike (cone/pyramid), sphere, arch (sides, arc, start, wall); live outline of the real shape while dragging (`shapePreview.ts`) | Partial: no torus, no separate cone (a spike with many sides is one), parameters are in the tool bar, no parameter dialog before placing | M | S-M |
| path_corner editing | Draw/edit path chains, insert nodes | Entity links drawn (`Links` in `EditorScene.tsx`), target fields autocomplete, Duplicate keeps keys | Missing: no "add next corner" (auto-name and link), no insert between, no path drawing tool | M (deathrun traps, trains) | M |
| Entity I/O view | Hammer 3.5: target lines; Source-era Hammer: I/O list. TB: link lines | Target/killtarget lines in 3D (`Links`), the picked entity's links highlighted; EntityForm lists "Sets off" / "Set off by" | Partial: no multi_manager fan-out lines, no master links, no broken-link flags, no list panel | H (deathrun, jail, fun maps) | M |
| Extrude / shear / vertex | TB: Shift-drag face extrude, vertex/edge/face moves, merge/split; Hammer: vertex tool, shear in 2D | Push/pull a face (`move_face`), vertex tool with corner, edge-middle and face-middle handles (`SceneExtras.tsx` VertexHandles), carve, merge, clip | Partial: no Shift-drag extrude into a new brush, no shear, no vertex merge/split | M | M |
| 2D ortho views | Top/front/side with grid, box create, move, resize | Top, front, side panes (`Layout.tsx`, `panes.ts`) with grid, snapping, box-pick (`Marquee.tsx`), box/shape create, gizmo move; layouts single, two, quad, one big + three | Partial: no 2D resize handles on the selection box (Hammer's 8 handles), shear missing | H | M |
| Linked groups / instances | TB linked groups; Hammer: none (func_instance is Source) | Groups, prefabs with origin/updates (`PrefabPanel.tsx`, prefab uids) | Missing: no live-linked copies (edit one, all follow) | M | L |
| Entity report / check problems | Hammer: Entity Report, Check for problems (Alt+P) with Fix | `Dialogs.tsx` EntityReport; Checks panel with live checks and Pick/Look; Budget panel for engine limits; Find missing files | Have (z-fighting check coming next) | H | - |
| Compile profiles | Hammer: run map expert with saved configurations; J.A.C.K. profiles | Compile panel quality presets Fast / Normal / Final, Playtest F5, bots learn the map | Partial: no saved custom profiles (own tool switches per profile) | L-M | S |
| Coordinates and axes | Hammer: axis labels in 2D views | Triad in every pane (X red east, Y green north, Z blue up), status bar X Y Z, Help > Coordinates and axes | Have | M | - |
| Transform by numbers | Hammer: Transform dialog; Unreal: Details panel | Inspect Transform section (Location, Rotation/Turn by, Size, Scale, scrubbing letters), Transform dialog, texture lock and scale lock | Have | M | - |

## Suggested order

1. Leak tracing polish (fly-along, nearest brush, auto-show): S-M, felt by every new mapper.
2. Face sheet gaps (Align to view, Alt+right-click apply): S.
3. 2D resize handles: M.
4. Torus, cone and a parameter preview: S-M.
5. Extrude and vertex merge/split: M.
6. Entity I/O view with broken-link flags: M, high value for deathrun/jail/fun maps.
7. path_corner tools, then compile profiles, then linked groups (L).

(The user approved 1-6 on 2026-11-13; they're being built in that order.)

## 2.0 extras (2026-12-16, branch editor-extras-120)

Approved by the user: triangulate, .prt view, background image, animated texture preview, rescale on
replace, .ol/.rmf prefab import, .rmf/.jmf export. (Several maps open and linked groups are out.)

- **Triangulate** (`editor/triangulate.rs`): an invalid solid is a brush with `shape` (each face's
  corners as the editor that made it drew them; `faces` keep a plane each, what Hammer writes to a
  .map). They come from .rmf/.jmf imports (corners off flat by more than 0.25 units, or a dent) and
  from the Vertex tool with "Allow invalid solids" (J.A.C.K.'s way). Checks (bad-brush, "Invalid
  solid") offers Triangulate first, Delete second; Brush > Triangulate invalid solids; the Vertex
  tool's button; MCP editor_triangulate. Bent faces are cut into triangles (folds turned convex),
  the solid's box is cut by its own face planes (a solid BSP, cell budget 4096), inside cells kept,
  touching cells joined while the union stays convex. Limits: 128 faces, 64 corners a face, 512 in
  all (real maps' biggest: 19 / 16 / 96). Plane tools (clip, carve, hollow, push/pull, merge, snap)
  refuse an invalid solid until it's triangulated; moves, turns and copies carry its corners.
- **.rmf/.jmf export** (`editor/rmfwrite.rs`): File > Export for Hammer / J.A.C.K.; MCP
  editor_export. Hammer keeps one visgroup per object (the first; noted), values up to 254 bytes
  (noted); TrenchBroom layers become visgroups. `real_maps_round_trip` (ignored; LS_TEST_MAPS_DIR)
  checks import(export(x)) == x on real sources.
- **Prefab libraries** (`editor/ol.rs`): Hammer .ol and J.A.C.K. .jol, and a whole .rmf/.jmf, via
  Prefabs > Add from a file. Directory checked first (inside the file, no overlaps, total no bigger
  than the file), 200 prefabs at most, one held at a time; invalid solids triangulated on the way in.
- **Rescale on replace** (`bulk::rescale`): Find and replace's "Keep the texture's size on the face";
  MCP editor_replace `rescale`.
- **Background pictures** (`tools/editor/extras.rs`, `BackgroundPictures.tsx`): View > Background
  pictures…, one per flat view, saved in the project (re-encoded PNG/JPEG, served only as an image
  with nosniff and a sandbox CSP), settings undoable. MCP editor_background. The file goes to
  `POST /api/tools/editor/background-upload` as it is (no base64; read as it arrives, stopped at
  32 MB); agents send big pictures in pieces (`part`, `more`). A project's picture this editor
  wrote is kept byte for byte when it opens again (`Picture::verify_stored`: plain PNG/JPEG layout,
  header size); anything else is re-encoded. A .jmf's background pictures are found beside it
  (stored path, its folder, `images/`) or named in the import notes.
- **Portals** (`extras.rs`, `PortalLayer.tsx`): the compile hands its .prt over after BSP; Map >
  Load a portal file / Show or hide portals; MCP editor_portals (summary, or near a point). Portals
  and the leak line belong to one document (its uid): another map open never shows them; at most
  2 000 000 portal corners are read.
- **Animated textures** (`textureAnim.ts`, `MapMaterials.setFrames`): +0..+9 play at 10 a second,
  View > Show toggled textures (+A) swaps to the +a..+j set. View settings live in the app
  (`/api/tools/editor/view`, MCP editor_view) so an agent's change shows at once.
