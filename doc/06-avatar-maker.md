# Avatar maker

## Two starting points

| Choice | Contents |
|---|---|
| **Start from a basic body** | editable manual body, every part already filled |
| **Start from an empty canvas** | standard skeleton, empty visual parts |
| Mas / Mbak Kacamata presets | complete characters from the approved film source |

Hero presets copy their definitions. Editing a copy **does not** touch the original — a test proves it.

## Fixed part IDs

The rig follows IDs, not display names. Rename freely; the ID stays:

```text
root · pinggul · badan · leher · kepala
bahu.L · bahu.R
lengan_atas.L · lengan_atas.R
lengan_bawah.L · lengan_bawah.R
tangan.L · tangan.R
paha.L · paha.R
betis.L · betis.R
kaki.L · kaki.R
```

Eighteen IDs. The renderer locates parts through these IDs, so changing a display name never breaks anything.

## Creating a part

1. Select a joint in the list.
2. Click **Create this part**.
3. Compose shapes: rectangle, rounded rectangle, ellipse, text — the same toolbox as the property maker.
4. The centre of the part canvas is the joint pivot. Whatever you draw rotates around that point.
5. **Save part to avatar** attaches it.
6. **Edit shape** modifies the same part instead of adding a copy.

Per-part advanced settings: offset, scale, rotation, visibility, layer order and rig ID.

## Bulk operations

| Button | Behaviour |
|---|---|
| **Fill missing parts** | only adds empty parts; existing parts are untouched |
| **Copy to the other side** | builds the mirrored counterpart of the selected part without overwriting an existing one |

`avatar_art::fill_missing_parts` and `copy_to_other_side` do this by inspecting IDs and `paired_role`, so `lengan_atas.L` pairs with `lengan_atas.R` without a hand-maintained table.

## Part library

Parts are dragged onto body-map slots. Slots:

```text
hair · head · body/clothing
upper arm L/R · forearm L/R · hand L/R
thigh L/R · shin L/R · foot L/R · accessory
```

Available shapes: `Capsule` (long), `Cuffed` (with cuffs), `Blocky` (boots/hats), `Disc` (palm), `Hair` (headscarf/styles), `Empty`.

Swapping one slot changes pixels only in that region. Measured in `rig_test`: shoe → boot changes 216 px within `y 372..404`; body → hoodie changes 966 px within `y 255..349`. Those numbers are why changing clothes does not secretly move the face.

## Face

Face channels are not bones. They live in `Pose`:

| Channel | Meaning |
|---|---|
| `look_x`, `look_y` | gaze direction |
| `jaw` | mouth open |
| `wide` | mouth width |
| `round` | mouth roundness |
| `curve` | smile vs frown |
| `teeth` | teeth visible |
| `brow` | brows |
| `eye_scale` | eye scale |
| `blush` | cheek blush |
| `blink` | blink amount |
| `eye_arc` | eye shape (`EyeArc`) |

Five eye shapes exist. The `happy` and `proud` styles are drawn as arcs, so they do not blink — a consequence of the style, not a bug.

Initial eyes and mouth on a new avatar are static shapes. They are not wired to expressions or lipsync until you write face channels, manually or through the assistant.

## Outfits

`Outfit` groups parts into clothing sets that can be swapped at once: body, arms and legs. `AccessoryFit` handles accessories pinned to specific bones (glasses to `head`, hat to `head`, headset to `head`).

Accessories follow head tilt because they are attached to the head bone, not to a screen position.

## Validation

On save:

- Every part must carry an ID the rig knows.
- Shapes must have positive dimensions; width/height at least 1 unit.
- Embedded images are limited to 16 MiB and 4096×4096 each.
- The whole project is limited to 64 MiB.

A violation refuses the save and names the offending part. The previous file is left untouched.

## Known limits

- Custom part types cannot be created from the library UI yet; new part kinds still go through `src/core/parts.rs`.
- Hands are palm plus thumb, not five separate fingers.
- Manual face shapes are not wired to expression channels automatically; connect them by hand or through the assistant.
