# Testing

## Running

```bash
cargo test --release
```

The release profile is used because several suites render thousands of frames; debug builds are too slow to give useful feedback.

## Test layers

| Layer | Location | Contents |
|---|---|---|
| Integration | `tests/*.rs` (23 suites) | cross-module behaviour: render, project, AI, export |
| Visual harness | `src/bin/*.rs` | PNG/MP4 artefacts meant for human inspection |
| Benchmarks | `perf_test`, `ai_perf_probe` | timings, no pass/fail threshold |

## Suite map

| Suite | Covers |
|---|---|
| `ai_actions` | parse, validate, apply AI action batches |
| `ai_chat` | history, memory, size limits |
| `ai_motion` | motion waypoints, easing, preservation of other channels |
| `ai_rig_controls` | bone control through AI, cycle rejection |
| `ai_scene` | scene generator, parsing, 12 scenes / 120 seconds limits |
| `ai_skills` | skill validation, limit of 20 |
| `ai_units` | seconds vs frames |
| `avatar_guided` | guided avatar flow |
| `avatar_usability` | avatar panel usability |
| `dub` | settings, audio placement, stale-result rejection |
| `editor_tools` | editor commands, tabs, modes, snap |
| `image_avatar` | images as avatar parts |
| `legacy_checks` | execution of older regression harnesses |
| `manual_avatar` | manual avatar from an empty canvas |
| `mas_style` | Mas Kacamata style conformance |
| `mp4_export` | MP4 writing, duration, container |
| `native_media` | native encode/decode, muxing |
| `pose_recording` | pose recording, explicit zero angles |
| `project_integrity` | load validation, asset references, bone cycles |
| `prop_maker` | properties, layers, public render output |
| `render_consistency` | preview and export share a path |
| `translation` | avatar translation, attachments travel along |

## Principles under test

**One render path.** `render_consistency` proves that a frame rendered for the preview and a frame rendered for export are identical at the same time. If two paths are ever introduced, this test fails before a user notices.

**Atomicity.** An AI batch that fails midway must not leave changes behind. `ai_actions` sends a batch with a valid action followed by an invalid one, then checks the project is unchanged.

**Preservation.** `animate_motion` may only change the channels it names. The test sets up leg and hand animation, runs a head action, then asserts legs and hands are untouched.

**Round-trip.** Saving and loading must produce an equivalent project, including zero-angle poses, attachments and embedded images.

## Adding a test

1. Name it after the behaviour: `attachment_travels_with_avatar`, not `test_5`.
2. Build the fixture inside the test instead of depending on files on disk.
3. Test user-visible behaviour, not getters.
4. One test, one reason to fail. If a test can fail for three reasons, split it.
5. If a test needs more than a few seconds, lower the fixture resolution — do not lower the coverage.

Skeleton:

```rust
#[test]
fn animate_translation_keeps_recorded_leg_motion() {
    let mut project = fixture_with_walk_cycle();
    let before = project.anim.clone();
    let action = parse_translation(0, &[(0.0, 340.0, 1580.0), (2.0, 1200.0, 1580.0)]);
    apply(&mut project, action).expect("action valid");
    assert_eq!(leg_channels(&project), leg_channels(&before));
}
```

## Visual harnesses

Some bugs are only visible to the eye: an arm lost inside the torso, outlines covering the fill, a head that is too large. The binaries in `src/bin/` write images for that.

```bash
cargo run --release --bin limb_sheet -- /tmp/limb.png
cargo run --release --bin stage_test
cargo run --release --bin worker_test
```

Inspect the artefact, then keep the useful ones in `doc/preview/` when they explain something.

## Reference numbers

From `perf_test` on the test machine:

```text
367×653   0.94 ms/frame  → 1062 fps
540×960   1.79 ms/frame  →  558 fps
270×480   0.50 ms/frame  → 1989 fps
```

From `worker_test`:

```text
start() does not block    : 0 ms
cancel                    : 5–10 ms after cancel()
UI responsiveness         : 501 samples, 0 ms average, 1 ms worst
```

These apply to the test machine. Do not quote them as a guarantee for other hardware.

## What testing does not prove

- The directing quality of an external AI model. The mock HTTP server proves the protocol, not intelligence.
- Windows builds and native Windows file dialogs on a Linux machine.
- Audio device behaviour on every ALSA/PipeWire configuration.
- "Good looking" output — only geometrically correct output.

If you claim any of the above, present evidence from a matching machine.
