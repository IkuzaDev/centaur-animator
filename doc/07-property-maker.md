# Property maker

## Concept

A property is a set of vector or image layers, positioned freely, attachable to bones, and able to appear or disappear at a given time. Boards, computers, title cards, decorations — all properties.

A new property starts from an empty canvas. **Start from scratch** clears the draft, undoably.

## Layers

| Kind | Important fields |
|---|---|
| Rectangle | position, size, stroke, colour |
| Rounded rect | same plus corner radius |
| Ellipse | position, x/y radius, colour |
| Text | content, font, size, colour, position |
| Image | embedded data, position, scale, opacity |

Layer order decides who covers whom. Layers can be duplicated, deleted, moved forward/backward and centred on the attachment point.

## Numeric controls

- Sliders with numbers you can type directly.
- **−/+** buttons change by one unit; `Shift` makes it 0.1.
- X/Y and rotation accept negative values and zero; stroke accepts zero.
- **0** resets position, rotation and stroke.
- Width and height are always at least 1 unit, with a reset to the initial size.

Limits: 512 layers per asset, layer size 1–4096 units.

## Adding to a scene

| Button | Result |
|---|---|
| **Add to library** | new project asset, without overwriting the source |
| **Add to scene** | also places it in the scene at the default position |
| **Export preset JSON** | moves a property between projects |
| **Import JSON** | loads a property from another project |

Persistence happens when the project is saved. A draft that was never added is lost when the window closes.

## Images as properties

Import PNG/JPEG/WebP via **Library → Properties → Import image as property**. The image becomes a native asset:

- Draggable, resizable and rotatable on the stage.
- Attachable to the rig via the attachment panel.
- Transparency and image data are **embedded** in the project — there is no path to a source file, so the project stays intact when moved to another machine.
- Limits: 16 MiB and 4096×4096 per image.

The property maker also accepts images as layers, so vectors and images can be mixed inside one property.

## Bone attachment

A property can be pinned to an avatar bone. Once attached:

- The property follows that bone's rotation and motion.
- The property follows avatar translation (`animate_translation` does not leave it behind).
- Attachment offset, scale and rotation are separate from the stage transform.

`Attachment { bone, offset, scale, rotation }`. The AI tool `fit_attachment` edits those three values with validation: `rotation` in radians, or `rotation_degrees` as an explicit alternative — both at once is rejected.

## Bundled library

New projects ship with ready vector shapes:

- FORTRAN board
- Blueprint
- Wooden desk
- Z4 computer
- Paper stack

For older projects, use **+ Mas Kacamata property pack**; assets with the same name are not added twice.

These are static shape adaptations. Grain textures, the wobbling shadow and the procedural JavaScript animation from the source have not been ported.

## Property or body part?

| Need | Use |
|---|---|
| Permanently attached to the body (glasses, hat) | avatar part or accessory |
| Standing on its own in the scene (desk, board) | property |
| Appears/disappears at a specific time | property with timing |
| Must follow a bone | property + attachment |

## Known limits

- Property rotation is stored in the model but the property renderer does not apply it yet. The rotation handle on the avatar changes the skeleton root rotation, not the property.
- Properties have no path animation of their own; movement comes from the avatar or from per-frame manual changes.
