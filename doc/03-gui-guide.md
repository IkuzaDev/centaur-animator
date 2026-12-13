# GUI guide

## Layout

The window is split into four regions, each with one job:

```text
┌─────────────────────────────────────────────────────────────────┐
│ toolbar: file · undo/redo · play · zoom · export · project      │
├──────────────┬──────────────────────────────┬───────────────────┤
│ LIBRARY      │ STAGE                        │ INSPECTOR         │
│ hero presets │ interactive canvas           │ Avatar · Object   │
│ properties   │ drag / scale / rotate        │ Rig · Bones       │
│ rig parts    │                              │ Script · AI       │
│              │                              │ Preset            │
├──────────────┴──────────────────────────────┴───────────────────┤
│ TIMELINE: transport · ruler · key diamonds · rig strip · music  │
└─────────────────────────────────────────────────────────────────┘
```

The rig sliders deliberately sit **under the timeline**, not behind their own tab: you change the pose without leaving the animation view. The rig is the pointer, the timeline is the film, and they are one surface.

![Workspace](preview/01-workspace.png)

## Toolbar

| Control | Function |
|---|---|
| Open | load a `*.json` project, validated before use |
| Save | write to the same file (temp file, then rename) |
| Save As | choose a new location |
| Undo / Redo | up to 64 entries, 32 MiB budget |
| Play / Pause | play from the playhead |
| Zoom | stage display scale (not project scale) |
| Export | open the MP4 export dialog |
| Indicator | project name, resolution, fps, dirty state |

Shortcuts: `Ctrl+O` open, `Ctrl+S` save, `Ctrl+Shift+S` save as, `Ctrl+Z` undo, `Ctrl+Shift+Z` / `Ctrl+Y` redo. Space plays/pauses **except** while a text field has focus.

## Stage

The stage shows the frame at the playhead time. Three interaction modes:

| Mode | Drag action | Used for |
|---|---|---|
| **Move** | slides the avatar as one object | placing the character |
| **Pose** | drags a limb, rotating a joint | building poses |
| **Part** | selects and swaps clothing slots | changing outfits |

Entering Pose mode shows the bones and stops playback. Joint points are prioritised when picking, with an eight-pixel screen tolerance that accounts for zoom and avatar scale. Bones dragged outside the original avatar box remain selectable; hidden or locked bones are excluded.

The drag target is taken from where the pointer went down and held until release, so the canvas does not jump when the avatar moves under the cursor.

Handles around the selected object: four corners for scale, one top handle for rotation, one point for the pivot.

## Library (left)

Three groups:

- **Hero** — character presets. Click to select, or drag onto the stage to place.
- **Properties** — vector shapes and images. Drag onto the stage to attach.
- **Parts** — body pieces for the drag & drop builder.

The panel is resizable between 200 and 300 px and never grows past its content: list rows and dropdowns are clamped, so switching tabs cannot stretch the panel over the stage. The same rule applies to the inspector on the right (280–520 px).

Drag & drop uses egui's `dnd_drag_source`/`dnd_drop_zone`, so the drop highlight is real, not simulated.

## Inspector (right)

| Tab | Contents |
|---|---|
| **Avatar** | close-up preview, name, hair, glasses, head size, face shape, palette, quick expressions |
| **Object** | transform of the selection: X/Y, scale, rotation, visibility, layer order |
| **Rig** | every pose channel in degrees: shoulder/elbow, spine lean/twist, hip/knee, head tilt/turn, gaze, mouth, brows, blush |
| **Bones** | bone list: name, role, parent, position, angle, length, width, lock |
| **Script** | script lines, phonetic spelling, duration; scenes with title, tag, background |
| **AI** | assistant chat, connection, skills, activity |
| **Preset** | save/load hero, property, pose, expression |

Numbers can be typed next to any slider. `Shift` switches to fine steps (0.1 units in the property maker).

## Timeline (bottom)

Three areas in one resizable panel:

1. **Transport & ruler** — playhead, play/pause, add frame, duplicate, delete.
2. **Frame grid** — one cell per frame. Click to move the playhead, drag to scrub.
3. **Rig strip** — columns of joint sliders for quick posing without opening the Rig tab.

The music panel sits on the right of the bottom area: track list and per-track controls (volume, pan, fade in/out, start, loop, mute/solo).

Only visible cells are drawn, so long projects do not slow down repaint.

## Daily workflow

### Building a new shot

1. Open a project or start a new one.
2. Drag a hero from the library onto the stage; position it in **Move** mode.
3. Switch to **Pose**, shape the first pose.
4. **Record pose** — writes the pose into the active frame, creating one if needed.
5. **+ Frame**, change the pose, record again.
6. Choose the interpolation on the destination frame: Smooth for fluid motion, Step for true frame-by-frame, Snap for accents, Pop for cartoon overshoot.
7. Press Play to check the result.
8. **Export**.

### Adding narration and dubbing

1. **Script** tab, type the lines.
2. **Auto Dub** → pick a locale or All languages → pick a voice → **Create dub + lipsync**.
3. Listen through the audio preview and check the lipsync.
4. Save the dub WAV if the project will move to another machine.

### Adding music

1. Music panel → import a file (WAV, MP3, OGG, FLAC, AAC, M4A).
2. Set volume, pan, fades, start time, loop.
3. Use mute/solo per track to compare mixes.

## Common questions

**Why does the animation not change when I move a slider?**
The rig sliders are a *working* pose. Changes only reach the film after **Record pose** or a key pose on a frame.

**Why does the export not include my last change?**
Export works on a snapshot taken when you press the button. Later edits are used by the next export. This is deliberate: a file must not change while it is being written.

**Why does the preview look cropped sometimes?**
At small preview sizes the outlines cover the fill. Film rendering is always full resolution, so this only affects the preview scale.

**Does the app autosave?**
No. The dirty indicator in the toolbar shows unsaved changes. Press `Ctrl+S` before closing.
