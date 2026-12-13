# Animation and keyframes

## Time model

A film is defined by `duration` (seconds) and `fps`. Frame count:

```text
render_frames() = round(duration * fps) + 1
```

The extra frame exists so a pose sitting exactly at the end of the duration has a home. Poses that fall exactly on a scene boundary map to the last frame instead of being rounded out of range.

Time in AI tools is in **seconds**; frames are used by the operations that genuinely work on the frame grid (`set_frames`, `face_frames`, `inspect_frames`). The two units are never mixed inside one tool.

## Keyframes

A key is a `Key2`: a time plus only the channels that changed.

```rust
Key2 {
    t: f32,
    frames: usize,
    pose: Pose,
}
```

A key stores **only the channels you touched**. If you later change an expression preset, everything you did not touch follows the new preset. Your animation does not freeze old numbers.

`keyframe::upsert` adds or updates a key at a given time. `key_at` searches with binary search, so a long timeline does not slow down sampling.

## Interpolation

Four types, all covered in tests and in the `anim_test` harness:

| Type | Behaviour | Fits |
|---|---|---|
| **Smooth** | smoothstep between keys | slow motion, natural transitions |
| **Step** | no tween, pose flips exactly at the key | true frame-by-frame animation |
| **Snap** | holds, then lands fast | hand movement, beats |
| **Pop** | overshoots the target by about 6% then settles | cartoon accents |

`keyframe::ease` maps these curves onto a 0–1 parameter. `keyframe::blend` applies the result to pose channels.

New timelines default to **Step**, not Smooth. If you are drawing frame by frame, an implicit tween destroys the drawings you already made. The AI scene generator uses Smooth for gesture interpolation, and that is an explicit per-action choice.

## Avatar translation

X/Y position is stored per frame, separately from the pose.

| Operation | Effect |
|---|---|
| Drag the avatar in Move mode | changes the active frame only |
| Edit X/Y in the inspector | same, per frame |
| `+ Frame` | carries the current position into the next frame |
| Duplicate frame | keeps the position |
| Record pose | stores position together with pose and bones |

Changing one frame **does not** shift the whole timeline. Transitions follow the interpolation of the destination frame: Smooth interpolates, Step jumps frame to frame.

Preview and export use the same position sampler (`anim::placement_at`). Attachments (properties pinned to a bone) travel with the avatar instead of being left at a world position.

### Translation through the assistant

`animate_translation` accepts a `placement` and 2–64 points:

```json
{
  "tool": "animate_translation",
  "placement": 0,
  "keys": [
    {"time": 0.0, "x": 340,  "y": 1580, "easing": "Step"},
    {"time": 1.0, "x": 340,  "y": 1580, "easing": "Smooth"},
    {"time": 3.0, "x": 1200, "y": 1580, "easing": "Smooth"}
  ]
}
```

X/Y are project pixels, time is in seconds. The action preserves existing leg motion, bone angles and face channels — only position changes. `inspect_motion` reads back the resulting position at several times before you commit.

## One sampler for everything

Preview, `CAH` and the export worker call the same function:

```text
anim::pose_resolved(project, placement, t):
  1. animation keyframes for this placement (if any)
  2. legacy tracks (projects from before the timeline existed)
  3. still pose
  → then the audio envelope overrides mouth channels (lipsync)
```

Duplicating that order in three places is exactly how a preview stops predicting the film. Now it cannot: there is one implementation.

## Flipbook

The timeline is an explicit flipbook. Every cell is one drawing, not the result of hidden interpolation.

| Control | Action |
|---|---|
| `+ Frame` | add an empty frame after the active one, carrying the current position |
| Duplicate | copy the active frame (pose + position) to a new frame |
| Delete | remove a frame; later frames shift |
| Record pose | write the working pose and position into the active frame |
| Key pose | same, but stores only the channels that changed |

Recording again on a frame that already has a key updates that key instead of adding a second key at the same time.

## Skeleton sampling

`keyframe::sample_skeleton` samples the pose at time `t` and applies it to the `Skeleton`, producing per-bone world angles. That is what makes bones actually move, rather than only channels changing.

The lighter `sample` is used for face channels and body poses that do not need world matrices.

## Measured performance

From `perf_test` on the test machine:

```text
367×653 (0.34×)   0.94 ms/frame   → 1062 fps
540×960 (0.50×)   1.79 ms/frame   →  558 fps
270×480 (0.25×)   0.50 ms/frame   → 1989 fps
```

Playback at 30 fps therefore uses roughly 6% of one frame budget. The renderer is not the source of lag.

## Known limits

- The timeline shows one active hero. Simultaneous multi-track editing is not implemented.
- Audio waveforms are not drawn in the timeline; only track markers.
- Property rotation is stored in the model but the property renderer does not apply it yet. The avatar rotation handle changes the skeleton root rotation.
- Opening a new project does not create a pose automatically; add a frame explicitly.
