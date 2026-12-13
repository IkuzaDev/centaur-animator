# Rig and posing

## Skeleton

The skeleton is a flat `Vec<Bone>`, not a pointer hierarchy. The parent is referenced by index.

```rust
Bone {
    name: "lengan_bawah.R",
    role: BoneRole::LowerArmR,
    parent: Some(5),
    x: 0.0, y: 46.0,
    angle: -0.16,
    len: 42.0,
    width: 23.0,
    visible: true,
    locked: false,
}
```

| Field | Meaning |
|---|---|
| `name` | display name, editable |
| `role` | fixed role, used by the renderer and the AI tools to locate a bone |
| `parent` | parent index; `None` means root |
| `x`, `y` | offset **local to the parent head**, not a world position |
| `angle` | radians; 0 means pointing up |
| `len` | bone length |
| `width` | body stroke width for that bone |
| `visible` | whether it is drawn |
| `locked` | not selectable on canvas, still transformed |

### Why local offsets

An offset local to the parent is the only representation that does not duplicate positions. The first version stored world positions and rotated them; limbs jumped to new places every time a parent rotated. Local offsets fix that structurally rather than with a patch.

`Skeleton::world(id)` accumulates rotation from the root down to `id`. Rotating the shoulder rotates the upper arm, forearm and hand — without touching their data.

## Bone roles

Twenty roles, used to find a bone without depending on its name:

```text
Root      Pelvis    Torso     Neck      Head
ShoulderL ShoulderR UpperArmL UpperArmR
LowerArmL LowerArmR HandL     HandR
ThighL    ThighR    ShinL     ShinR     FootL FootR
Accessory Helper
```

`Accessory` is for attached props (glasses, hats). `Helper` is for guide bones that draw nothing. The renderer uses roles to decide what a bone looks like; the AI tools use roles to change the right thing without guessing indices.

## Operations

| Operation | Behaviour |
|---|---|
| Add child | new bone at the tip of the selected bone, parent set automatically |
| Delete | children are re-parented to the deleted bone's parent and stay visually in place |
| Re-parent | cycles rejected; pointing at itself or a descendant is refused with a message |
| Lock | still transformed, not clickable on canvas |
| Hide | not drawn, still evaluated |
| Presets | `chibi standard`, `tall` |

Parent rotation always accumulates. Rotating the spine therefore rotates the head, arms and everything inside the torso — which is how digital animation is expected to behave, not how an image editor behaves.

## Pose

`Pose` stores channels, not bones. Bones hold rest geometry; the pose holds deviations:

| Group | Channels |
|---|---|
| Arms | left/right shoulder, left/right elbow |
| Body | lean, twist |
| Legs | left/right hip, left/right knee |
| Head | tilt, turn |
| Face | gaze x/y, jaw open, mouth wide, mouth round, smile curve, teeth, brows, eye scale, blush, blink |
| Eyes | five shapes (`EyeArc`) |

Face channels are consumed by the face renderer; there are no fictitious eye or mouth bones. This matters for the AI tools: `face` writes pose channels instead of searching for bones that do not exist.

## Angle limits

Every joint has a sensible range, and that range is enforced in two places: while dragging on the canvas, and while validating an AI batch. Limits prevent anatomically impossible poses; they are not there to restrain creativity — if you need another range, change the table in `src/core/ai_controls.rs` (`channel_ranges`) and in the bone editor.

Out-of-range values are **rejected before commit**, never silently clamped. The error names the channel and the offending value.

## Posing with the pointer

A canvas drag becomes joint rotation:

```text
pointer down ──► capture joint world position and mode
pointer move ──► angle = atan2(dy, dx) around the joint
                 rotation delta applied to that bone only
pointer up   ──► commit into the working pose
```

`posing::rotate_delta` converts a screen-space angle into a bone-local angle. `posing::move_joint` moves a joint (rather than rotating it) and carries its children.

`bodyparts::pick_bone` picks the nearest bone with joint priority, using a screen tolerance converted into project units. `DRAG_RAD_PER_PX` sets rotation sensitivity per pixel; it is deliberately small so fine motion stays possible.

## Quick poses

Three ready-made poses, recorded into a frame with one click:

| Pose | Contents |
|---|---|
| **Rest** | arms slightly open, neutral legs |
| **Wave** | one hand raised, head slightly tilted |
| **Point** | one arm straight ahead, torso slightly twisted |

Recording stores zero angles explicitly, so a rest pose survives sampling and reload identically.

## The pose you see vs the pose you store

The rig sliders are a working pose. They change what the stage shows and do **not** automatically enter a keyframe. To reach the film, record them into a frame.

The reason is practical: nudging a slider should not create dozens of junk keyframes. One explicit record button is clearer than invisible implicit saving.

## Common mistakes

| Symptom | Cause |
|---|---|
| Arm disappears inside the torso | arm angle 0 with a wide stroke on a narrow shoulder; widen the shoulder or change the angle |
| Limbs jump after rotating a parent | pose data stores world positions instead of local offsets |
| Elbow sits on the shoulder | parent offset added without accumulating rotation |
| Head fills the canvas | head radius supplied in pixels and then scaled again |
| Pose changes after save/load | recording did not store zero angles explicitly |

All five happened at some point and are now closed; they are documented here so they stay closed.
