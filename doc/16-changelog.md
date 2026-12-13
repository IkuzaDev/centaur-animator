# Changelog

Format follows Keep a Changelog; versions follow semver. The project is pre-release: `0.x` versions may change the inter-module API without notice, but the project file format stays compatible.

## [0.1.0] — unreleased

The first release that works end to end: open the app, build a character, animate it, add voice, export MP4.

### Added

**Rig and posing**
- Humanoid skeleton with 20 roles (`Root` … `FootR`, `Accessory`, `Helper`), editable position, angle, length, width, visibility and lock.
- Offsets local to the parent; rotation accumulates from the root, so rotating a shoulder rotates the arm and hand beneath it.
- Re-parenting with cycle rejection; deleting a bone re-parents its children.
- Joint picking with priority and an eight-pixel screen tolerance.
- Three quick poses: Rest, Wave, Point.
- Rig slider strip under the timeline: pose without leaving the animation view.

**Animation**
- Explicit frame timeline with add, duplicate, delete and re-capture.
- Keyframes store only the channels that changed.
- Four interpolations: Smooth, Step, Snap, Pop.
- Per-frame avatar translation with transitions taken from the destination frame.
- One sampler (`anim::pose_resolved`, `anim::placement_at`) shared by GUI, CLI and worker.
- Skeleton sampling produces per-bone world angles, not just pose channels.

**Avatar**
- Vector avatar maker with 18 fixed part IDs.
- Two starting points: editable base body, or empty canvas.
- Fill missing parts without overwriting; copy to the mirrored side.
- Part library with slots and shapes (Capsule, Cuffed, Blocky, Disc, Hair, Empty).
- Outfits and accessories pinned to bones.

**Properties**
- Multi-layer property maker: rectangle, rounded rect, ellipse, text, image.
- Layer ordering, duplicate, delete, centre.
- PNG/JPEG/WebP import as embedded assets.
- Bone attachment with offset, scale and rotation.
- Bundled library: FORTRAN board, blueprint, desk, Z4 computer, paper stack.

**Audio**
- Edge TTS auto-dub with a catalogue of 318 voices across 140 locales.
- Per-frame RMS lipsync with percentile normalisation and silence suppression.
- Multi-track music: volume, pan, fades, start, loop, mute/solo.
- Two-pass normalisation to −14 LUFS with peak limiting.
- Audio preview that drives the animation clock.

**Export**
- MP4 H.264 (OpenH264) + AAC (FDK-AAC) with no external dependency.
- Worker on its own thread with per-frame progress and 5–10 ms cancellation.
- Working folder beside the destination for atomic renames.
- PNG stills, SRT export, export presets.

**AI assistant**
- 42 typed editor tools with atomic per-batch validation.
- Full control: canvas, scenes, avatars, bones, faces, keyframes, properties, media, presets, editor.
- SOUL/AGENTS context files, four built-in skills.
- Activity panel with JSON parameters and execution receipts.
- OpenAI-compatible endpoint with URL normalisation and rejection of credentials in URLs.
- Key storage: DPAPI on Windows, mode 0600 on Linux.

**CLI**
- `CAH` renders a film without a GUI: script JSON, WAV, TTS, resolution, fps, preview.
- `CAH --help` prints usage; unknown flags exit 2.
- 17 visual harness binaries for checks that need eyes.

### Changed

- Engine modules moved to `src/core/`, interface modules to `src/ui/`; `lib.rs` registers everything with `#[path]`.
- New projects default to Step interpolation.
- Preview and export are guaranteed to share one render path (enforced by `render_consistency`).

### Fixed

- Recorded poses never reached the frame: bone angles are now stored per key and override the skeleton sampler.
- A bulky torso swallowed every click: bulk penalty plus horizontal drag for large parts.
- Arm angle conversion from the JS source; head bone rotation.
- Changing one frame's X/Y no longer shifts the whole timeline.
- `inside_round_rect` panic when the radius equalled half the width.
- Head radius scaled twice, making the head fill the canvas.
- Half-resolution preview made stills look cropped.
- Library panel (Hero / Properties / Parts) stretched over the stage on tab switch: list rows, property buttons, part dropdowns and the panel itself are now width-bounded, and the scroll areas no longer size to their content.

### Compatibility notes

- New fields use `#[serde(default)]`; older projects still open.
- New face channels do not change the meaning of existing ones.
- MP4 output is not guaranteed byte-identical across encoder versions.

### Known incomplete

- Property rotation is stored but not applied by the property renderer.
- Audio waveforms are not drawn in the timeline.
- The timeline shows one active hero; no simultaneous multi-track editing.
- Custom part types cannot be created from the library UI.
- Hands are palm plus thumb.
- Windows build and native file dialogs are unverified on Linux.

## Documentation translations

The documentation was originally written in Indonesian and translated to English for the public repository. The English set in `doc/*.md` is now the source of truth; when behaviour changes, update the English files first.
