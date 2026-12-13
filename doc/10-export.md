# Export

## Two paths, one result

| Path | Caller | Output |
|---|---|---|
| GUI | Export button / `export_video` | MP4 at the chosen location |
| Headless | `CAH --out file.mp4` | MP4 + SRT + preview PNG |

Both paths use the same `film::draw_frame` and the same `worker`/`export` code. The preview cannot lie about the export.

## Worker flow

```text
press Export
  → snapshot Project
  → worker::start(project, out, audio, reps)    (returns in ~0 ms)
per UI frame
  → Job::poll()                                 (non-blocking, no lock)
worker
  → render frame → native_video::Encoder (H.264)
  → send Progress::Frame(n, total)
done
  → Progress::Muxing
  → mux audio (AAC, loudnorm)
  → Progress::Done { path, frames, secs }
```

Progress updates are throttled to roughly 10 per second so the UI is not flooded.

## Job states

`worker::Progress`:

| Variant | Meaning |
|---|---|
| `Frame(n, total)` | frame n of total |
| `Muxing` | video finished, muxing audio |
| `Done { path, frames, secs }` | finished, with frame count and duration |
| `Failed(String)` | failed, with the reason |
| `Cancelled` | cancelled by the user |

Four states, not three. `Cancelled` is distinct from `Failed` because the handling differs: partial files are removed and the previous output is preserved.

## Cancellation

`Job::cancel()` sets an atomic flag. The worker checks it:

- on every frame,
- during finalisation,
- during audio muxing.

Measured stop time is 5–10 ms after `cancel()` on the test machine. The half-written file is deleted; the existing output is untouched.

## Snapshot

The project is copied when the button is pressed. Edits made during the render **do not** change the file being written and are not used by that render. This is a design decision, not a limitation: an MP4 must not change content while it is being written.

## Encoder

| Parameter | Value |
|---|---|
| Video codec | H.264 (OpenH264, built from source) |
| Profile | medium |
| CRF | 18 |
| Pixel format | yuv420p |
| Encoder threads | 2 |
| Colour conversion threads | 1 |
| Lookahead | 8 frames |

The RGBA buffer is reused for the whole export and the part library is built once per export. Frames stream straight into the encoder — no whole film held in RAM, no per-frame temporary PNGs.

**Memory bound:** about one RGBA frame plus the encoder buffer. At 1080×1920 that is under 20 MB, outside project data.

The accepted consequence: encoder version changes can alter the bitstream size. MP4 output is not guaranteed byte-identical across versions.

## Audio muxing

- Two-pass normalisation to −14 LUFS with peak limiting.
- AAC encoding.
- Audio shorter than the video is padded with silence to the video duration.
- The buffer is released before muxing, so peak memory does not land in the final phase.

## Working folder

Every job gets a unique working folder **next to** the destination, not in `/tmp`. The reason: an atomic rename is only possible within one filesystem.

```text
target:  /home/user/Video/film.mp4
workdir: /home/user/Video/.film-work-<id>/
         ├─ picture.mp4
         ├─ mix.wav
         └─ log.txt
```

With no audio, `picture.mp4` is moved atomically into place — no full copy. Failures and cancellations keep the previous output, and the working folder is cleaned automatically.

## Still frames

`worker::render_still(project, t, path)` renders a single frame to PNG at time `t`, through the same path. Used for thumbnails and visual proof.

`CAH --preview out.png` uses this function.

## Repetition

`reps` repeats the entire film N times inside one file. Useful for short clips that need a long loop. Minimum value is 1; the final frame count is computed with an overflow check (`checked_mul`), so an oversized request is refused with a message instead of panicking.

## Subtitles

`scene::to_srt` produces SRT from the script and scenes. The GUI exports it via `export_subtitles`; `CAH` writes it next to the MP4.

## Verifying the result

```bash
./target/release/CAH --out /tmp/check.mp4 --preview /tmp/check.png
ls -l /tmp/check.mp4 /tmp/check.png
```

What must be true:

- The MP4 is not zero bytes.
- The PNG shows the first frame, not an empty black canvas.
- MP4 duration matches the project `duration` within one frame.
- Audio is audible when `--wav` was supplied.

Using `ffprobe` to inspect the result is fine as a verification tool, but it is **not** a runtime dependency.

## Export symptoms

| Symptom | Cause | Action |
|---|---|---|
| "invalid export duration/FPS" | `duration` or `fps` is zero/NaN | fix it through `set_project` |
| "frame count too large" | `duration × fps × reps` overflows | reduce duration or reps |
| Export finishes with no audio | audio not loaded, or muxing failed | read `Failed` and load the WAV |
| Previous file disappeared after a failure | should not happen | report it; the design preserves the old output |
| Export is slow at 1080×1920 | CPU rendering, not GPU | reduce the test resolution, or wait: minutes |
| UI freezes during export | not correct behaviour | report it with frame count and machine |
