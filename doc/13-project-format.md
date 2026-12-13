# Project format and storage

## Project file

A single JSON file, any extension (usually `.json`). Recommended name: `<title>.ca.json`.

Saving uses a safe write pattern:

```text
1. write to <name>.tmp
2. validate the serialisation
3. rename <name>.tmp → <name>
```

A validation failure never overwrites the old file. The temp file is cleaned up.

## `Project` schema

```json
{
  "name": "Demo",
  "width": 1080,
  "height": 1920,
  "fps": 30.0,
  "duration": 12.0,
  "heroes": [ ... ],
  "props": [ ... ],
  "hero_placements": [ ... ],
  "prop_placements": [ ... ],
  "attachments": { "0": { "bone": 12, "offset": [0, 0], "scale": 1.0, "rotation": 0.0 } },
  "tracks": [ ... ],
  "anim": { "0": [ { "t": 0.0, "frames": 0, "pose": { ... } } ] },
  "envelope": { ... },
  "background": "#EFE4CB",
  "background_image": null,
  "images": [ ... ],
  "script": { "lines": [], "scenes": [] },
  "caption": { ... },
  "dub": { ... },
  "audio_file": null,
  "master_volume": 1.0,
  "voice_volume": 1.0,
  "music_volume": 1.0,
  "voice_stabilize": false,
  "audio_tracks": [ ... ]
}
```

| Field | Type | Notes |
|---|---|---|
| `name` | string | project name in the toolbar |
| `width`, `height` | u32 | canvas resolution, validated positive |
| `fps` | f32 | must be > 0 and finite |
| `duration` | f32 | seconds, must be > 0 and finite |
| `heroes` | `Hero[]` | character definitions |
| `props` | `Prop[]` | property definitions |
| `hero_placements` | array | X/Y, scale, flip per hero |
| `prop_placements` | array | position and visibility window per property |
| `attachments` | map index → `Attachment` | properties pinned to bones |
| `tracks` | `Track[]` | legacy animation (pre-keyframe) |
| `anim` | map index → `Key2[]` | keyframes per placement |
| `envelope` | `Envelope` | lipsync curve |
| `background` | `#RRGGBB` | background colour |
| `background_image` | `Layer?` | embedded background image |
| `images` | `Layer[]` | embedded project image assets |
| `script` | `Script` | script and scenes |
| `caption` | `CaptionStyle` | subtitle styling |
| `dub` | `dub::Settings` | TTS settings |
| `audio_file` | string? | WAV reference |
| `master_volume`, `voice_volume`, `music_volume` | f32 | mix gains |
| `voice_stabilize` | bool | voice level stabilisation |
| `audio_tracks` | `AudioTrack[]` | music tracks |

Fields marked `#[serde(default)]` may be absent: older projects still open and receive defaults.

## Compatibility rules

1. New fields must have defaults.
2. New channels must not change the meaning of existing ones.
3. Bad ranges are rejected when **written**, not clamped when read. An old project that is already too long is not silently trimmed.

## Presets

```text
presets/
  heroes/Mas_Kacamata.json
  props/Kartu_Judul.json
  poses/Menunjuk.json
  expressions/SENYUM_MIRING.json
```

| Priority | Location |
|---|---|
| 1 | `$ANIM_STUDIO_PRESETS` |
| 2 | `presets/` next to the executable |
| 3 | Linux `~/.config/anim-studio/presets` · Windows `%APPDATA%\anim-studio\presets` |

File names are sanitised through `safe_stem`: `../../etc/passwd` becomes `etc_passwd`. There is no path out of the preset folder.

Default presets are created on first run (`seed_defaults`). Deleting the folder recreates them — except for presets you authored yourself, which are genuinely gone.

## User data outside the project

| File | Contents | Location |
|---|---|---|
| `assistant-memory.json` | chat history and memory notes | configuration folder |
| connection settings | `base_url`, `model`, `api_key` | configuration folder (DPAPI on Windows, 0600 on Linux) |
| `dub-audio/` | TTS WAV cache | configuration folder |
| `presets/` | user presets | see the table above |

None of this travels with a project. To move a project together with its audio, use **Save dub WAV** and ship that file.

## Size limits

| Item | Limit |
|---|---|
| Whole project | 64 MiB |
| Single image | 16 MiB |
| Image dimensions | 4096×4096 |
| Layers per property | 512 |
| Layer size | 1–4096 units |
| Stored chat messages | 100 |
| Memory notes | 8,000 characters |
| Undo | 64 entries / 32 MiB |

Images are stored **embedded** in the JSON. That explains why the 64 MiB project limit makes sense: one 4096×4096 image can eat most of the budget.

## Diagnosing a broken project

| Cause | Sign |
|---|---|
| Invalid JSON | parse error naming line and column |
| `fps` or `duration` zero/negative | validation error naming the field |
| Missing asset reference | error naming the index that does not exist |
| Bone cycle | error naming the bone indices forming the cycle |
| Size limit exceeded | error naming the limit that was crossed |

A project is never "half opened and quietly repaired". If validation fails, it is not loaded.
