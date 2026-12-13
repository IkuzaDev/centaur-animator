# Headless CLI

## Binaries

| Binary | Function |
|---|---|
| `CA` | the GUI application |
| `CAH` | renders a film without a GUI |

The rest are visual test harnesses (see [12-testing.md](12-testing.md)).

## `CAH` flags

| Flag | Default | Meaning |
|---|---|---|
| `--out <path>` | `film.mp4` | MP4 destination |
| `--script <path>` | built-in demo script | script JSON |
| `--wav <path>` | none | narration audio for lipsync and muxing |
| `--tts` | off | measure line durations with Edge TTS |
| `--preview <path>` | `preview.png` | PNG of the first frame |
| `--width <px>` | 1080 | canvas width |
| `--height <px>` | 1920 | canvas height |
| `--fps <n>` | 30 | frames per second |
| `-h`, `--help` | — | print usage and exit |

Unknown flags refuse to run with exit code 2 instead of starting a render.

Examples:

```bash
# demo film
./target/release/CAH --out film.mp4

# script + audio
./target/release/CAH --script script.json --out film.mp4 --wav voice.wav

# let TTS measure durations
./target/release/CAH --script script.json --out film.mp4 --wav voice.wav --tts

# landscape
./target/release/CAH --script script.json --out film.mp4 --width 1920 --height 1080
```

Output: `<out>` (H.264 + AAC, −14 LUFS), `<out without extension>.srt`, and `<preview>`.

## Script format

```json
{
  "lines": [
    {"id": "hook", "text": "Hello, I am Mas Kacamata.", "say": "", "dur": 4.6}
  ],
  "scenes": [
    {
      "name": "hook", "t0": 0.5, "t1": 6.3,
      "title": "TITLE", "tag": "small label",
      "bg": "#EFE4CB", "line": 0, "placement": 0
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `lines[].id` | line identifier |
| `lines[].text` | text shown as the subtitle |
| `lines[].say` | phonetic spelling for TTS; empty means use `text` |
| `lines[].dur` | measured speech duration; `0` with `--tts` lets the app measure it |
| `scenes[].t0`, `t1` | scene time range in seconds |
| `scenes[].bg` | background colour `#RRGGBB` |
| `scenes[].line` | index of the script line shown |
| `scenes[].placement` | index of the active avatar |

If a `dur` is zero and `--tts` is not given, duration is estimated from text length (roughly 12 characters per second, minimum 2 seconds).

## Internal pipeline

```text
read script
  ├─ validate JSON (failure → exit 1 naming the bad field)
  ├─ fill durations (TTS or estimate)
  ├─ build scenes if none exist
  ├─ TTS per scene → combined WAV + envelope
  ├─ render frames 0..N
  │     film::draw_frame → Canvas → H.264 encoder
  ├─ mux audio (−14 LUFS, AAC)
  ├─ write SRT
  └─ render the PNG preview
```

Every step uses the same functions as the GUI. There is no "headless-only" path.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | invalid script, read failure, or TTS failure |
| 2 | unknown CLI flag |

Errors go to stderr and name the offending field or path.

## Harness binaries

Beyond `CAH` there are 17 visual harnesses. All of them write artefacts you can inspect by eye:

| Binary | Artefact |
|---|---|
| `anim_test` | pose strips, keyframe checks |
| `anim_play_test` | playback frame sequences |
| `asset_sheet` | character asset sheet |
| `frame_test` | flipbook checks |
| `hand_probe` | hand geometry |
| `limb_sheet` | limb sheet |
| `motion_probe` | motion geometry |
| `mp4_probe` | container validation |
| `part_test` | part picking |
| `perf_test` | render speed |
| `play_strip` | animation strip |
| `preset_test` | preset round-trip |
| `probe` | general probe |
| `rig_test` | pixel-level rig checks |
| `stage_test` | stage geometry |
| `worker_test` | separate-thread export |
| `ai_perf_probe` | AI batch latency |

Examples:

```bash
cargo run --release --bin rig_test
cargo run --release --bin perf_test
cargo run --release --bin asset_sheet -- /tmp/assets.png
```

## Running on a headless server

`CAH` needs no X11, which is what lets the pipeline run in CI:

```bash
cargo build --release --bin CAH
./target/release/CAH --out out/film.mp4 --width 540 --height 960 --fps 24
```

For the GUI on a machine without a monitor, use Xvfb:

```bash
Xvfb :99 -screen 0 1600x1200x24 &
DISPLAY=:99 ./target/release/CA
```
