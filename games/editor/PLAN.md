# Beton editor roadmap

The first release should let someone build a small 2D scene, try it, and keep editing without touching JSON or losing work. Use Unity's desktop editing conventions as the reference for layout, shortcuts and behavior. Keep the existing Rust game and component APIs usable.

## First implementation pass

The desktop editor now has resizable panes, Scene and Game tabs, a Project and Console dock, menu actions, and Play, Pause and Step controls. Splitter positions and the bottom tab persist on Windows. The editor parks the original world during Play and restores its selection and camera on Stop. Undo and redo retain up to 64 scene snapshots. Restoring a snapshot clears selection until persistent object IDs are available.

Engine changes cover staged scene replacement, temporary-file saves, retention of unregistered components, sprite size and rotation, stale handle invalidation, and texture tracking in Session. Missing textures currently abort a load with a diagnostic. Both the physics and default plugin builds passed the reload test after adding physics to the compatibility check.

Desktop checks at 1280 × 720 covered selection, resizing, moving a sprite with a visible handle, undo, Play, Pause, Step and Stop. Still verify high DPI and save/reopen with a disposable project. Next implement asset drag-and-drop, improved Inspector editing and dedicated camera state. The remaining checkboxes include partial milestones.

## What the first session should feel like

Open the sample project. Drag a texture from Project into Scene. Name it Player, move it with the handles, and add Velocity in Inspector. Press Play and watch it move through the game camera. Pause, advance one tick, and inspect its runtime position. Stop and find Player selected at its original position. Undo the last edit, redo it, save, and reopen.

## Default workspace

```text
 File   Edit   Assets   GameObject   Component   Window   Help
                         [Play] [Pause] [Step]                    Layout
┌──────────────────┬──────────────────────────────────────┬─────────────────┐
│ Hierarchy      + │ Scene  | Game                        │ Inspector     🔒│
│ Search           │ ──────────────────────────────────── │ Player          │
│ ▾ Main *         │ [Q]   Grid   Snap   Local / Global   │ ▾ Transform     │
│   Main Camera    │ [W]                                  │   Position X Y Z│
│   ▾ Player       │ [E]         ↑ Y                      │   Rotation   Z  │
│       Weapon     │ [R]         ◇──→ X                   │   Scale    X Y  │
│     Ground       │              Player                  │ ▾ Sprite        │
│                  │                                      │   Texture  ...  │
├──────────────────┴──────────────────────────────────────┤   Tint     ...  │
│ Project | Console                         Search        │ ▾ Velocity      │
│ ▾ Assets         │ Assets / Sprites                     │   Linear  X Y Z │
│   Scenes         │ [Player]  [Weapon]  [Ground]         │   Angular       │
│   Sprites        │                                      │ [Add Component] │
└──────────────────┴──────────────────────────────────────┴─────────────────┘
 Ready                                               Errors 0  Warnings 0
```

Use compact neutral gray panels, thin dividers, square tabs, aligned numeric fields, and a single selection accent. Reserve a distinct tint for Play. Keep tooltips and shortcut hints on hover. At 1440 × 900 start with a 240 px hierarchy, 320 px inspector and 220 px bottom dock. Let users resize them. At 1280 × 720 keep the viewport usable and move overflow actions into menus. These sizes are starting points for testing.

## Milestone 1 — A working desktop layout

Deliver this first so the layout can be judged in the running editor.

- [ ] Record the current sample scene and verify selection, reparenting, gizmos, Play and Save before changing the shell. Use a disposable project copy.
- [x] Guard Save during Play, including shortcuts. Preserve the pre-Play snapshot. Report restoration failures and keep the snapshot available for recovery.
- [ ] Extract the shell, toolbar and panel views from `src/main.rs`. Keep one selection model and route keyboard and menu actions through the same command handlers. Text fields own typing and editing shortcuts while focused.
- [ ] Prototype resizable splitters and tab switching with the current zgui and wgpu surface. Verify resizing, pointer capture, focus and coordinate mapping at 100% and 150% display scaling before committing to a docking implementation.
- [x] Move Assets out of Hierarchy into a bottom Project tab. Add a Console tab fed by real build, load and plugin diagnostics. Clicking the status message opens Console.
- [x] Replace the wrapping toolbar with menus, centered playback controls and viewport tools. Expose existing Scene and Game modes as tabs. Hide unfinished commands or explain disabled states.
- [ ] Persist splitter positions and active tabs in per-user settings. Provide Window → Reset Layout.

**Exit test** — Resize each pane, switch tabs, pick and move an object, inspect it, save, reopen, and reset the layout. No clipped controls or displaced picking. Capture both target window sizes for review.

## Milestone 2 — Direct scene editing

- [ ] Build undo/redo around create, delete, duplicate, rename, reparent, transform and component edits. One drag makes one history entry. Escape cancels. Track unsaved changes against the last save.
- [ ] Connect Project thumbnails to drag previews, world-space placement, hierarchy drops and Inspector texture assignment. Dropping outside a valid target cancels cleanly.
- [ ] Support Q/W/E/R for pan, move, rotate and scale, F to frame selection, Ctrl+D to duplicate, F2 to rename, Delete, Ctrl+Z and Ctrl+Y. Keep snapping, add local/global axes and show the game camera bounds.
- [ ] Extend existing hierarchy search and reparenting with range selection, multi-select and clear insertion markers. Reject cycles. Preserve world pose on reparent by default.
- [ ] Use collapsible component sections, inline vectors, draggable numeric labels, reset actions and searchable Add Component. Extend `src/inspector.rs` with metadata for ranges, enums and asset references. Keep the JSON field walker as a fallback.

**Exit test** — Create a parent and two sprites from Project, move both, reparent one and undo back to the original scene. Redo and verify the same hierarchy and poses after reopening.

## Milestone 3 — Safe scenes and Play mode

Start the engine work alongside milestone 1. Require these checks before relying on the editor for production scenes.

- [ ] In Beton's scene loader, validate into a temporary world and commit only on success. Preserve unknown components and missing asset references. Round-trip sprite size, rotation and shader references. Write through a temporary file with recoverable replacement.
- [ ] Give serialized objects persistent identities distinct from runtime handles. Invalidate old handles across world clears. Use persistent identity for selection restoration, undo and object references.
- [ ] Keep an edit world and a separate runtime copy. Play starts the copy. Pause stops simulation, Step advances one fixed tick, and Stop discards the copy. Preserve edit history, selection, unsaved edits and editor camera. Runtime Inspector changes are temporary.
- [ ] Keep scene navigation independent from the game camera. Route gameplay input only to the focused Game view. Rendering two views must never advance simulation twice.
- [x] Stage plugin replacement before unloading the working version. Keep old code loaded until its components and callbacks are gone. On failure retain the working scene, report the error and offer retry.

**Exit test** — Run the first-session workflow above. Also test malformed component data, missing textures, unknown components, failed plugin builds and Save during Play. Verify the original scene file and unsaved authoring state survive every failure.

## Milestone 4 — Custom workspaces and reusable assets

- [ ] Drag tabs to dock, split, rearrange and maximize panels. Save named layouts and recover from invalid settings. Add floating windows after testing multi-window input and GPU surfaces.
- [ ] Index assets with persistent identifiers so moves and renames preserve references. Add folders, breadcrumbs, filtering, previews, import settings and missing-reference repair.
- [ ] Add prefab creation, linked instances, per-property overrides, Apply and Revert. Test nested hierarchies and reference remapping before adding nested prefabs.

**Exit test** — Create two instances, override one, rename its source texture, reopen the project and verify both instances, the override and the layout.

## Runtime follow-up

Share frame preparation between the standalone runner and editor Session. Keep simulation ticks separate from rendering, consume input edges once, and use one elapsed-time policy for asset eviction. Benchmark representative sprite counts and deep hierarchies before changing transform storage or render batching. Keep existing games building throughout.

Run `cargo test -p editor`, `cargo test -p beton --lib` and `cargo test -p beton --lib --features physics` for relevant changes. Use `cargo run -p editor` for the desktop checks. Add regression tests for each reported data-loss case. The sample project is the first acceptance fixture, with existing games used for compatibility checks.
