# AI assistant

## Principle

The assistant never writes files and never runs a shell. It sends a typed `Action`; the application validates it and applies it to the `Project` through the same editor path a click would take. If one action inside a batch fails, the whole batch is rejected and nothing is half-applied.

The important consequence: a wrong command cannot corrupt a project. The model can only propose actions that are either refused or accepted.

## Connection

Fill in the **Settings** panel:

| Field | Rule |
|---|---|
| `base_url` | HTTP/HTTPS, no credentials in the URL, no query, no fragment |
| `model` | exactly as the provider names it |
| `api_key` | may be empty for a local server |

`ai_scene::endpoint` normalises the URL:

```text
https://api.example.com                     → https://api.example.com/v1/chat/completions
https://api.example.com/api/v1              → https://api.example.com/api/v1/chat/completions
https://api.example.com/v1/chat/completions → used as-is
```

Settings are stored after a 700 ms pause, when a request is sent, or when the app closes normally. They live in the user configuration folder, **separate** from project files:

| OS | Handling |
|---|---|
| Windows | encrypted with DPAPI per account |
| Linux | file mode 0600, not encrypted |

**Clear saved API key** wipes the secret. HTTPS transport verifies certificates; redirects are disabled so a bearer token never hops hosts.

## Tool catalogue

42 tools. The names below are exactly what the model sends.

### Inspection and planning

| Tool | Function |
|---|---|
| `inspect` | project summary: canvas, fps, duration, heroes, properties, scenes |
| `search_project` | search assets, bones, scenes and narration with real indices |
| `inspect_motion` | 2–120 samples of the resolved pose: FK joint angles, angular speed, static-bone proportion |
| `inspect_frames` | read keys over a frame range |
| `update_plan` | write `pending` / `in_progress` / `completed` steps shown in the panel |
| `capabilities` | catalogue of bone names, slots, channel ranges, editor commands |

`inspect_motion` is numeric inspection, not a screenshot or vision model. It gives the model angles so it can check its own work.

### Canvas and scenes

| Tool | Function |
|---|---|
| `set_project` | name, width, height, fps, duration, background |
| `add_scenes` | add scenes: title, tag, background colour, time range |
| `edit_scene` | modify an existing scene |
| `set_script` | replace the whole script |
| `set_caption` | caption style |

### Avatar

| Tool | Function |
|---|---|
| `add_avatar` | place a hero preset at X/Y with scale and flip |
| `edit_avatar` | replace the full hero object |
| `patch_avatar` | change selected appearance fields without resending the whole object |
| `move_avatar` | change placement position |
| `assign_part` | assign a part to a slot, optionally `mirrored` |

`patch_avatar` exists because resending a full `Hero` to change one colour is wasteful and risky: fields you did not mention can change by accident.

### Rig and bones

| Tool | Function |
|---|---|
| `edit_bone` | change one bone: name, role, parent, position, angle, length, width |
| `move_joint` | move a joint to X/Y together with its children |
| `face` | write face channels at one time, optionally until a later time |
| `face_frames` | write face channels over an explicit frame range |

`face` uses seconds; `face_frames` uses frame indices and does **not** extend an existing timeline. Bad ranges are rejected before commit.

### Animation

| Tool | Function |
|---|---|
| `set_frames` | write keys starting at a frame |
| `delete_frames` | delete N frames |
| `animate_motion` | 2–64 waypoints: bone angles and face/body channels with easing |
| `animate_translation` | 2–64 position waypoints, preserving existing motion |
| `keyframe_template` | example of a valid key structure |

`animate_motion` only changes the channels it names. Ask for head movement and already-animated legs and hands stay untouched.

```json
{
  "tool": "animate_motion",
  "placement": 0,
  "keys": [
    {"time": 0.0, "bones": {"head": -0.1}, "channels": {"jaw": 0.2}, "easing": "Smooth"},
    {"time": 0.8, "bones": {"head": 0.15}, "channels": {"jaw": 0.6}, "easing": "Smooth"}
  ]
}
```

Easing: `Smooth`, `Snap`, `Pop`, `Step`.

### Properties

| Tool | Function |
|---|---|
| `add_prop` | add a vector property to the scene |
| `edit_prop` | modify an existing property |
| `move_prop` | change property position/rotation |
| `fit_attachment` | attachment offset, scale, rotation |

`rotation` is always radians. `rotation_degrees` is an explicit alternative for `add_prop`, `move_prop` and `fit_attachment`; sending both is rejected.

### Media and export

| Tool | Function |
|---|---|
| `load_audio` | load a WAV, enable the lipsync envelope |
| `clear_audio` | detach audio, return mouth control to keyframes |
| `auto_dub` | run Edge TTS + lipsync |
| `cancel_dub` | stop a dub job |
| `export_video` | export MP4 through the dialog |
| `cancel_export` | cancel a running export |
| `export_subtitles` | export SRT |
| `export_preset` | export the selected avatar preset |
| `import_preset` | import a hero/property/pose/expression preset |

### Project and editor

| Tool | Function |
|---|---|
| `open_project` | open a project (dialog) |
| `save_project` | save; always goes through Save As |
| `editor` | open a tab/panel, change mode, overlays, snap, cancel export |

`editor` takes an `EditorCommand` and optional `placement`/`prop`. That is what makes "open the bone tab and show bones" an action rather than a verbal instruction.

## Execution limits

| Limit | Value |
|---|---|
| Agent rounds per message | 12 |
| Actions per batch | 48 |
| Requests per message | 6 |
| Stored history messages | 100 |
| Messages sent to the model | newest 24, max 48 KB |
| Local memory notes | 8,000 characters |
| Local skills | 20 |
| Per-request timeout | 120 seconds |

These are the numbers the code enforces, not advice.

## Context sent with each request

- Active goal and step plan
- Playhead, selection (avatar/property/frame/bone)
- Actual rig and valid channel ranges
- Scenes, timeline summary, memory notes
- Active skills
- Execution receipts from the previous turn
- Compact project snapshot

The internal snapshot uses compact JSON; project files stay human-readable JSON. That separates what the model needs from what the file format needs.

### SOUL/AGENTS context files

`ai_context_files` supports two global instruction files:

| File | Role |
|---|---|
| `soul_path()` | persona and standing rules |
| `agents_path()` | additional operational rules |

`discover` looks in the configured folder; `read_raw`, `save_soul` and `save_agents` manage the contents; `truncate` enforces `MAX_CONTEXT_CHARS`; `sanitize` strips characters that cannot be sent. Both fall back to `DEFAULT_SOUL` and `DEFAULT_AGENTS` when absent.

These files are context, not code. They change tone and preference, not technical capability.

## Skills

Four built-in skills:

| Skill | Focus |
|---|---|
| Scene Director | shot structure, timing, rhythm |
| Character Animator | pose, bone interaction, gesture |
| Property Designer | composition, visual hierarchy |
| Result Inspector | checks results before declaring completion |

A skill is an instruction playbook, not a code plugin. They can be enabled, disabled and edited; up to 20.

## Activity

The activity panel shows the model request, the planned action list, JSON parameters, elapsed time, batch results, failures and cancellations.

**Done** in that panel means the action batch was applied to the project — not that a video finished exporting. For export state, look at the editor job indicator.

Activity log entries do not survive an app restart. Chat history does, in `assistant-memory.json`.

## Cancelling

**Stop assistant** discards a response still in flight. A batch that was **already** applied stays applied and can be undone through editor history. Manual edits made while waiting invalidate the older actions.

## Privacy

- Chat history and memory live in the local configuration folder, never in the project.
- API keys never enter project files.
- Agent mode sends avatar, property, scene details and keyframe excerpts to the endpoint you configured.
- No telemetry, and no built-in endpoint is contacted without configuration.

## Known limits

- Chat Completions is non-streaming; there is no token streaming and no display of internal reasoning.
- Directing quality depends on the model used. Mock-server tests prove the protocol, not an external model's judgement.
- Narration stays text; there is no automatic TTS or image generation inside assistant actions (auto-dub is a separate, explicit action).
