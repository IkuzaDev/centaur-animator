# Architecture

Centaur Animator is a single Rust crate with one library and many binaries. All the intelligence lives in the `anim_studio` library; the binaries only package it into an interface.

```text
        ┌──────────────────────┐        ┌──────────────────────┐
        │  CA (GUI, eframe)    │        │  CAH (headless CLI)  │
        │  src/main.rs + ui/*  │        │  src/bin/headless.rs │
        └──────────┬───────────┘        └──────────┬───────────┘
                   │                               │
                   └───────────────┬───────────────┘
                                   ▼
                     ┌─────────────────────────────┐
                     │   anim_studio (src/lib.rs)  │
                     │   core/*  — 40 engine mods  │
                     └──────────┬──────────────────┘
                                ▼
        ┌───────────┬───────────┬───────────┬────────────┐
        │ project   │ film      │ render    │ export     │
        │ (state)   │ (frame)   │ (vector)  │ (RGBA/MP4) │
        └───────────┴───────────┴───────────┴────────────┘
```

## Five layers

| Layer | Modules | Responsibility |
|---|---|---|
| **Model** | `project`, `scene`, `rig`, `skeleton`, `parts`, `keyframe`, `placement`, `attachment`, `image_asset` | Pure data plus operations without I/O. All `Serialize`/`Deserialize`. |
| **Sampling** | `anim`, `posing`, `lipsync`, `ai_motion` | Turns time (`t`) into a concrete pose. Draws nothing. |
| **Render** | `render`, `film`, `text`, `export::Canvas` | Rasterises vectors into an RGBA buffer. One path for every consumer. |
| **Media** | `native_video`, `native_audio`, `mux`, `dub`, `ffpath`, `preview_audio` | Encode/decode, mux, loudness, voice synthesis. |
| **Orchestration** | `worker`, `ai_actions`, `ai_chat`, `ai_scene`, `ai_controls`, `preset` | Runs long jobs, translates AI requests, stores assets. |

The rule that holds: a lower layer never calls a higher one. `render` does not know `worker` exists. `anim` does not know a GUI exists. That is what lets `CAH` render a film without opening a window.

## One frame, end to end

```text
t (seconds)
  │
  ├─ anim::placement_at      → avatar X/Y at t
  ├─ anim::pose_resolved     → pose: keyframes → legacy tracks → still pose
  ├─ lipsync envelope        → overrides mouth channels when audio is active
  ▼
film::draw_frame(canvas, project, t)
  ├─ background (colour / image)
  ├─ hero: render::draw_hero_rigged  (per bone, fixed draw order)
  ├─ prop: render::draw_prop_transformed
  ├─ caption panel + scene title
  ▼
Canvas (RGBA8) → PNG (still) or native_video::Encoder → picture.mp4
```

`draw_frame` is used by the GUI preview, still export, and the MP4 worker. No duplication.

## Core module map

| Module | Key contents |
|---|---|
| `project` | `Project`, `HeroPlacement`, `PropPlacement`, `Track`, `Key`, `AudioTrack`, `Envelope`, `CaptionStyle` |
| `rig` | `Hero`, `Pose`, `Limb`, `Leg`, `Mouth`, `EyeArc`, `Expression`, `Proportions`, `Palette`, `Prop`, `PropShape` |
| `skeleton` | `Bone`, `BoneRole` (20 roles), `Skeleton` (FK, editing, cycle validation) |
| `parts` | `Slot`, `PartShape`, `Part`, `PartLibrary`, `Outfit`, `AccessoryFit`, `PartDrag` |
| `keyframe` | `Key2`, `Interp`, `sample`, `sample_skeleton`, `upsert`, `blend`, `ease` |
| `anim` | `pose_resolved`, `placement_at`, `set_position_at`, `with_envelope` |
| `render` | `draw_hero`, `draw_hero_rigged`, `draw_prop*` — the only body rasteriser |
| `film` | `draw_frame`, `draw_frame_sk`, `draw_frame_into` — full frame composition |
| `text` | embedded fonts (Jost, Alfa Slab One, Oleo Script), `measure`, `wrap`, `draw` |
| `export` | `Canvas` RGBA, PNG `Encoder` |
| `native_video` | OpenH264 encoder |
| `native_audio` | AAC decode/encode, resample, normalise |
| `mux` | MP4 writing, `MuxReport`, two-pass loudnorm |
| `dub` | `Settings`, `Runner`, `generate`, `Job`, `Event` — Edge TTS |
| `lipsync` | `read_wav`, jaw/wide/round envelope |
| `worker` | `Progress`, `Job`, `start`, `render_still`, `preview_pose` |
| `ai_actions` | `Action` (30+ variants), `apply`, `parse`, `snapshot`, `capabilities` |
| `ai_motion` | `MotionKey`, `TranslationKey`, `animate`, `inspect`, `translate` |
| `ai_scene` | `generate`, `complete`, `parse`, `endpoint` |
| `ai_controls` | channel range validation, `ensure_frames`, `write_channels` |
| `ai_context` | `TaskStep`, `TaskStatus`, `validate_plan`, `tools` |
| `ai_context_files` | SOUL/AGENTS context, `MAX_CONTEXT_CHARS`, `discover`, `truncate` |
| `ai_chat` | `Message`, `Memory`, `chat` — history and notes |
| `ai_settings` | `Settings { base_url, model, api_key }`, `path` |
| `ai_skills` | `Skill`, `defaults`, `validate`, `context` |
| `ai_activity` | `State`, `Activity`, `describe` |
| `preset` | preset root, `save_*`/`load_*`, `seed_defaults`, `safe_stem` |
| `placement` | `HERO_W`, `HERO_H`, `PAD`, `hero_box`, `find_hero_slot` |
| `posing` | `move_joint`, `rotate_delta` — drag maths |
| `avatar_art` | `Part`, `BODY_PARTS`, `fill_missing_parts`, `copy_to_other_side` |
| `bodyparts` | `pick_bone`, `aim_angle`, `slots_for`, `DRAG_RAD_PER_PX` |
| `props` | `builtin()` — starter property library |
| `heroes` | hero presets: `mas_kacamata`, `mbak_kacamata`, `mas_glasses_up`, `blank` |
| `prop_maker` | `blank`, `shape`, `validate`, `duplicate`, `reorder`, `pick`, `center` |
| `image_asset` | `ImageAsset`, `Layer`, `RigLayer`, `draw`, `draw_rig` |
| `attachment` | `Attachment`, `bounds` |
| `scene` | `Script`, `Scene`, `Line`, `Cue`, `to_srt` |
| `ffpath` | ffmpeg/ffprobe lookup (optional legacy path) |
| `preview_audio` | preview playback, decode worker |

## UI module map

| Module | Panel |
|---|---|
| `shell` | window frame, toolbar, status bar |
| `ui_workspace` | four-region layout, panel resizing |
| `ui_stage` | interactive stage: drag, scale, rotate, handles |
| `library` | hero, property and part library |
| `inspector` | right-hand tabs (Avatar / Object / Rig / Bones / Script / AI / Preset) |
| `ui_flipbook` | frame timeline, transport, key diamonds |
| `ui_pose`, `ui_bones` | rig slider strip and bone editor |
| `ui_avatar`, `ui_parts`, `ui_builder` | avatar maker and slot builder |
| `ui_prop_maker`, `ui_images` | property maker and image assets |
| `ui_dub`, `ui_audio`, `ui_tracks`, `ui_audio_minimal` | dub, music tracks, mixer |
| `ui_ai` | assistant chat, skills, activity, settings |
| `ui_preset` | save/load presets |
| `ui_attach` | property-to-bone attachment |
| `ui_theme`, `ui_icons` | theme tokens and vector icons |

## State and mutation

- One source of truth: `Project`. There is no parallel UI state that could diverge.
- Every user-visible mutation enters the Undo history (max 64 entries, 32 MiB budget; a single oversized snapshot is still kept).
- The worker receives a **snapshot** of `Project` when an export starts. Later edits do not change a half-written file.
- The AI assistant submits `Action`s, not command text. Batches are validated atomically: if one action fails, none are applied.

## Threading

| Thread | Work |
|---|---|
| UI (main) | draws frames, polls progress, handles input |
| Export worker | render + encode + mux, communicates through a channel |
| Dub worker | per-scene TTS synthesis, progress events |
| Preview audio worker | decode + output device |
| HTTP | chat/generator requests in the background, per-request timeout |

There is no shared lock between UI and worker: the worker holds a copy, the UI holds the original.
