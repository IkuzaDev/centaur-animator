# Troubleshooting

Symptoms first, causes second. If your symptom is not listed, gather three things before reporting: the version (`git rev-parse --short HEAD`), the command you ran, and the raw error text.

## Build

| Symptom | Cause | Action |
|---|---|---|
| `pkg-config` fails for `alsa` | `libasound2-dev` missing | install the dev package |
| `xkbcommon` not found | Wayland/XKB headers missing | `libxkbcommon-dev`, `libwayland-dev` |
| `cmake: not found` | `fdk-aac-sys` needs CMake | `apt install cmake` |
| `nasm: not found` | OpenH264 build needs NASM | `apt install nasm` |
| `error: linker not found` on Windows | incomplete MSVC build tools | install the C++ workload |
| Full rebuild every time | `target/` was removed or features changed | keep the incremental cache |
| `E0463` | target triple not installed | `rustup target add <triple>` |

## Application

| Symptom | Cause | Action |
|---|---|---|
| No window on Linux | no display | run inside a desktop session, or use Xvfb |
| Black render | no OpenGL context | check the GPU driver, or use software GL |
| Missing text | fonts absent from `assets/` | keep the `assets` folder next to the binary |
| Preview empty, export fine | preview scale too small | enlarge the stage panel |
| App exits on a large export | out of memory | reduce resolution or duration |

## Projects

| Symptom | Cause | Action |
|---|---|---|
| "project not valid" on open | broken JSON or missing required field | read the parse error: line and column are named |
| Changes lost after closing | never saved | `Ctrl+S`; watch the dirty indicator |
| Images missing after moving machines | images were not embedded (older version) | re-import the images |
| Pose changed after reload | older pose recording did not store zero angles | re-record the pose; current versions store them explicitly |
| Project refuses to save | over 64 MiB | shrink images or asset resolution |

## Animation

| Symptom | Cause | Action |
|---|---|---|
| Slider does not change the film | working pose not recorded | **Record pose** or key pose onto a frame |
| Motion jumps | Step interpolation on the destination frame | choose Smooth |
| Motion too slow | keys too far apart | add an intermediate key, or change duration |
| Pose at the end of the duration missing | pose exactly on the boundary | it maps to the last frame; check the frame count |
| Arm inside the body | shoulder angle and stroke width disagree | widen the shoulder or change the arm angle |

## Audio

| Symptom | Cause | Action |
|---|---|---|
| No sound | no audio device | check ALSA/PipeWire and read the error |
| Mouth moves, no voice | audio not loaded or muted | `load_audio`, check mute/solo |
| Dub fails as too long | audio does not fit even at 3× | lengthen the scene or shorten the text |
| Lipsync late | silence padding shifts audio | check line durations and scene `t0` |
| WAV missing after a move | reference points at the local cache | **Save dub WAV** |
| Empty voice catalogue | asset missing, offline | the catalogue opens offline from `assets/edge-voices.json` |
| TTS fails entirely | no internet | synthesis requires a network connection |

## AI assistant

| Symptom | Cause | Action |
|---|---|---|
| 401 / 403 | wrong or expired API key | re-enter it, save the connection |
| 404 | malformed `base_url` | see the URL normalisation rules in [08-ai-assistant.md](08-ai-assistant.md) |
| Model returns prose instead of actions | model does not support the action JSON format | switch model or leave agent mode |
| "wrong format, correcting once" | response did not match the schema | one automatic correction attempt; if it still fails, rephrase |
| Action applied but result is odd | model chose the wrong tool | read the activity panel: the JSON parameters are visible |
| 12-round limit reached | task too large | split it across messages |

## Export

| Symptom | Cause | Action |
|---|---|---|
| "invalid duration/FPS" | `duration`/`fps` zero or NaN | fix through `set_project` |
| "frame count too large" | `duration × fps × reps` overflow | reduce duration or reps |
| MP4 without audio | audio not loaded or muxing failed | check `Failed` and load the WAV |
| Export is slow | CPU rendering | lower resolution, or wait: minutes |
| UI freezes during export | not correct behaviour | report it with the frame count |
| Leftover files in the destination | job force-killed | delete `.film-work-*` folders |

## Performance

| Symptom | Cause | Action |
|---|---|---|
| Slow repaint | very large project | split scenes; only visible timeline cells are drawn |
| Slow project load | large embedded images | reduce image resolution |
| High RAM | embedded images plus undo | fewer images, shallower undo |
| Export slower after edits | the snapshot is retaken | expected; export always uses a snapshot |

## Reporting a bug

Include:

1. `git rev-parse --short HEAD`
2. OS and version
3. Minimal reproduction steps
4. The raw error text (not a summary)
5. For visual issues, the PNG output rather than a description

Without the first four points a report cannot be verified and will be sent back for details.
