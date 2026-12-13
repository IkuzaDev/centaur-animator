# Audio and dubbing

## The audio path at a glance

```text
script (text / say)
   │
   ├─ Edge TTS (Rust, online)  → WAV per scene
   │        └─ atempo ≤3× when narration runs long
   ├─ lipsync (per-frame RMS)  → jaw/wide/round envelope
   ├─ music tracks (multi)     → mix
   └─ normalise −14 LUFS       → AAC → mux into MP4
```

No Python, FFmpeg or `edge-tts` CLI needs installing. The TTS client and the audio processing are inside the binary.

## Auto-dub

In **Script → Auto Dub**:

1. Pick a locale, or **All languages**.
2. Search the catalogue for a voice.
3. Adjust rate, pitch and volume if needed.
4. **Create dub + lipsync**.

Bundled catalogue: 318 voices across 140 locales (`assets/edge-voices.json`). **Refresh catalogue online** pulls the current list from the Edge TTS service without blocking the UI. A manual voice ID can still be typed.

The catalogue opens offline; **synthesis** needs a network connection. A different voice does not translate the text — the locale sets pronunciation, not language.

### What the dub does

- Reads `say`, falling back to `text` for each line.
- Places audio at scene times.
- Fills silence between lines.
- Builds the lipsync envelope.
- Speeds up long narration by at most 3× with pitch preserved (`atempo`).
- Fails with a clear message when narration still does not fit — the fix is a longer scene, not a cut sentence.

The job can be cancelled. Results that went stale because the project changed are **not** applied, so an old dub never overwrites new edits.

### Storage

| Item | Location |
|---|---|
| WAV reference and dub settings | inside the project |
| Generated WAV files | the configuration cache (`dub-audio/`) |
| Per-scene cache | re-synthesises only the scenes that changed |

To move a project to another machine, use **Save dub WAV** so the audio travels with it. The reference in the project points at the local cache, not at a portable file.

## Lipsync

`lipsync::read_wav` reads 16/24/32-bit PCM. Other formats must be converted first — a deliberate limit, since a full audio decoder stack is not the point of this project.

Envelope recipe:

```text
1. RMS per frame (project fps)
2. normalise to the p12–p96 percentile band
3. power 1.25 (sharpens the difference)
4. suppress silence
→ jaw / wide / round channels
```

The envelope **overrides** keyframe mouth channels while audio is active. `clear_audio` returns control to keyframes. That order matters: adding on top of keyframes produces a mouth that shakes twice.

## Audio preview

Preview plays real audio while the playhead runs:

- Play/pause, seek and loop follow the playhead.
- The audio clock drives animation, so a slow repaint skips frames instead of slowing the voice.
- Decoding and the output device are handled by a worker; the UI never blocks.
- If no device is available you get an error message, not silence.
- **Mute preview** is available.

## Multi-track music

The music panel handles several tracks at once:

| Control | Meaning |
|---|---|
| Name | track label |
| Volume | per-track gain |
| Pan | stereo left/right |
| Fade in / fade out | ramp length at the edges |
| Start time | when the track begins |
| Loop | repeat until the film ends |
| Mute / Solo | remove from the mix |

Master, voice and music volume are separate. Accepted formats: WAV, MP3, OGG, FLAC, AAC, M4A.

Tracks appear in the timeline as markers with the playhead position. Waveforms are not drawn yet.

## Loudness normalisation

The final mix is normalised in two passes to −14 LUFS (a common video platform target) with peak limiting. This is not "raise the volume": gain is measured, applied, then measured again.

`mux::measure_lufs` is available to verify the result. Audio shorter than the video is padded with silence to the video duration — the video is never cut to match the audio.

## Common problems

| Symptom | Cause | Action |
|---|---|---|
| Dub fails with "narration too long" | audio does not fit even at 3× | lengthen the scene or shorten the text |
| Mouth moves but there is no sound | audio not loaded, or the track is muted | check `load_audio` and mute state |
| No sound at all | no audio device | check ALSA/PipeWire, read the error |
| Lipsync feels late | shorter audio plus padding shifts it | check line durations and scene start times |
| WAV missing after moving machines | reference points at the local cache | use **Save dub WAV** |
| Old dub overwrote a new edit | should not happen | stale results are rejected; if it does, file a bug |

## Data structures

| Type | Contents |
|---|---|
| `dub::Settings` | locale, voice, rate, pitch, volume, scene range |
| `dub::Runner` | TTS service discovery and execution |
| `dub::Clip` / `dub::Output` | per-scene clips and the combined result |
| `dub::Event` | progress, done, failed, cancelled |
| `project::Envelope` | per-channel lipsync curve |
| `project::AudioTrack` | one music track |
| `native_audio::decode` | decode into internal PCM |
| `mux::mux` / `mux_cancellable` | write audio into the container |
