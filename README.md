# Centaur Animator

A 2D chibi character animation studio for desktop — full rig editor, vector avatar maker, property builder, an AI assistant that drives the editor, Edge TTS auto-dub, and MP4 export. All of it inside one Rust binary. No Electron, no Python at runtime, no external FFmpeg.

[![Rust](https://img.shields.io/badge/rust-2021-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-linux%20%7C%20windows-lightgrey.svg)](#requirements)

![Workspace](doc/preview/01-workspace.png)

---

## Table of contents

- [Features](#features)
- [Quick start](#quick-start)
- [Screenshots](#screenshots)
- [One renderer, two consumers](#one-renderer-two-consumers)
- [Repository layout](#repository-layout)
- [Documentation](#documentation)
- [AI assistant](#ai-assistant)
- [Headless CLI](#headless-cli)
- [Requirements](#requirements)
- [Testing](#testing)
- [Third-party licenses](#third-party-licenses)
- [Contributing](#contributing)

---

## Features

| Area | Capability |
|---|---|
| **Rig** | Humanoid skeleton with 20 bone roles, per-joint position, angle, length and width, free parenting without cycles, automatic mirroring |
| **Pose** | Live posing from the slider strip under the timeline, three quick poses (Rest / Wave / Point), per-frame pose recording |
| **Animation** | Explicit frames, keyframes with Smooth / Step / Snap / Pop interpolation, per-frame avatar translation, one sampler shared by preview and export |
| **Avatar** | Vector avatar maker, 18 fixed part IDs (`bahu.L`, `lengan_atas.L/R`, …, `kepala`), fill missing parts, copy to the mirrored side |
| **Properties** | Multi-layer property maker (rect, rounded rect, ellipse, text, image), layer ordering, bone attachment |
| **Images** | PNG/JPEG/WebP import as native properties, embedded in the project, per-scene background |
| **Audio** | Edge TTS auto-dub across languages (318 voices / 140 locales bundled), amplitude lipsync, multi-track music, −14 LUFS normalisation |
| **Script** | Script lines plus scenes, caption styling, SRT export |
| **Export** | MP4 H.264 + AAC, PNG stills, per-frame progress, a cancel button that actually stops the worker |
| **AI** | 42 typed editor tools through chat, project context, skills, activity log, OpenAI-compatible endpoint |
| **CLI** | `CAH` renders a film without a GUI; 17 visual harness binaries |

## Quick start

### Linux

```bash
sudo apt install build-essential pkg-config cmake nasm \
     libx11-dev libxkbcommon-dev libxcursor-dev libxrandr-dev \
     libxi-dev libgl1-mesa-dev libwayland-dev libasound2-dev

cargo build --release
./target/release/CA
```

### Windows

1. Rust MSVC toolchain from [rustup.rs](https://rustup.rs) plus Visual Studio Build Tools (C++ workload).
2. CMake and NASM on `PATH` — needed to build the codecs under `vendor/`.
3. `cargo build --release` → `target\release\CA.exe`.

The resulting binary needs no Python, pip, FFmpeg, FFprobe or TTS setup. OpenH264 and AAC encoders are compiled in; muxing and loudness normalisation run in Rust. See [NATIVE-MEDIA.md](NATIVE-MEDIA.md).

### Cross-build Windows from Linux

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

## Screenshots

| | |
|---|---|
| ![Workspace](doc/preview/01-workspace.png) | ![Pose mode](doc/preview/03-pose-mode.png) |
| Four-panel workspace: library, stage, inspector, timeline | Pose mode: drag a limb and its joint rotates |
| ![Rendered frame](doc/preview/02-rendered-frame.png) | |
| A frame produced by the same renderer that feeds the MP4 | |

Add new images to [`doc/preview/`](doc/preview/) — the naming convention and recommended sizes are in [doc/preview/README.md](doc/preview/README.md).

## One renderer, two consumers

`src/lib.rs` exposes the whole engine as the `anim_studio` library. The GUI binary (`CA`) and the headless binary (`CAH`) both call the same render path (`film::draw_frame`, `anim::pose_resolved`). There is no export-only path that could drift away from the preview.

The honest consequence: exporting 1080×1920 on the CPU takes minutes, not seconds. Preview at 367×653 measures 0.94 ms/frame.

## Repository layout

```text
src/
  main.rs            GUI binary CA — four-panel layout
  lib.rs             anim_studio library surface
  core/              40 engine modules: render, rig, keyframe, AI, dub, export
  ui/                22 interface modules: workspace, stage, inspector, timeline, AI
  bin/               CAH + 17 harness binaries
tests/               23 integration suites
assets/              embedded fonts + Edge TTS voice catalogue
vendor/              local mp4box + fdk-aac-sys
licenses/            third-party codec licenses
doc/                 full documentation
  preview/           screenshots and stills
tools/               development helpers
```

## Documentation

| Document | Contents |
|---|---|
| [doc/00-index.md](doc/00-index.md) | Documentation map |
| [doc/01-architecture.md](doc/01-architecture.md) | Layers, data flow, dependency rules |
| [doc/02-build.md](doc/02-build.md) | Per-OS prerequisites, vendored codecs, cross-build |
| [doc/03-gui-guide.md](doc/03-gui-guide.md) | Workspace, panels, daily workflow |
| [doc/04-rig-and-pose.md](doc/04-rig-and-pose.md) | Skeleton, bone roles, angle limits, posing |
| [doc/05-animation.md](doc/05-animation.md) | Keyframes, interpolation, flipbook, translation |
| [doc/06-avatar-maker.md](doc/06-avatar-maker.md) | Body parts, part library, outfits |
| [doc/07-property-maker.md](doc/07-property-maker.md) | Multi-layer properties and attachment |
| [doc/08-ai-assistant.md](doc/08-ai-assistant.md) | 42 tools, context, skills, settings |
| [doc/09-audio-and-dub.md](doc/09-audio-and-dub.md) | Edge TTS, lipsync, LUFS, multi-track |
| [doc/10-export.md](doc/10-export.md) | Export worker, encoder, mux, output geometry |
| [doc/11-cli.md](doc/11-cli.md) | `CAH` flags, script format, harnesses |
| [doc/12-testing.md](doc/12-testing.md) | Suites, adding tests, visual proof |
| [doc/13-project-format.md](doc/13-project-format.md) | `project.json` schema, presets, caches |
| [doc/14-troubleshooting.md](doc/14-troubleshooting.md) | Symptoms and causes |
| [doc/15-contributing.md](doc/15-contributing.md) | Code style, commits, review |
| [doc/16-changelog.md](doc/16-changelog.md) | Version history |

## AI assistant

The assistant runs inside the app against any OpenAI-compatible endpoint (`base_url` + `model` + `api_key`). It never writes files on its own: every request becomes a typed `Action`, is validated, then applied to the `Project` through the same editor path a click would use. Batches are atomic and land in the Undo history.

Commands it understands:

```text
Move the avatar from left to right over 2 seconds, keep the leg animation.
Add a 3-second opening scene titled "MORNING" with background #EFE4CB.
Create a sitting pose, then record it on frames 12 through 36.
Export MP4 1080x1920 at 30fps to result.mp4.
```

Full tool list, arguments and validation limits: [doc/08-ai-assistant.md](doc/08-ai-assistant.md).

## Headless CLI

```bash
# built-in demo film
./target/release/CAH --out film.mp4

# your own script plus dubbed audio
./target/release/CAH --script script.json --out film.mp4 --wav voice.wav

# let TTS measure each line
./target/release/CAH --script script.json --out film.mp4 --wav voice.wav --tts

# different resolution
./target/release/CAH --script script.json --out film.mp4 --width 1920 --height 1080
```

Produces `film.mp4` (H.264 + AAC, normalised to −14 LUFS), `film.srt`, and `preview.png`. Run `CAH --help` for the full flag list.

## Requirements

- Rust stable, edition 2021.
- Linux: X11 or Wayland with OpenGL, ALSA for audio.
- Windows: MSVC toolchain, CMake, NASM.
- 2 GB RAM is enough for 1080×1920 at 30 fps.

## Testing

```bash
cargo test --release
```

23 integration suites cover render consistency, keyframes, pose recording, rig control, AI actions, dubbing, MP4 export, project integrity and performance. The binaries under `src/bin/` are visual harnesses that write inspection-ready PNG/MP4 output.

## Third-party licenses

Codecs are built from source under `vendor/`: OpenH264 (Cisco), FDK-AAC (Fraunhofer IIS), mp4box-rs. Full texts live in `licenses/`; binary distributions must ship that folder.

## Contributing

See [doc/15-contributing.md](doc/15-contributing.md). Short version: one change per purpose, `cargo test --release` green, no comments in the code — explanations belong in `doc/`.

---

MIT © Centaur Animator contributors
