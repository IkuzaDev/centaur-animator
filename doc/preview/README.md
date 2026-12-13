# Preview assets

Every screenshot used by the README and the documentation lives here, so images have one obvious home and the repository never accumulates stray PNGs at the root.

## What is in this folder

| File | Shows |
|---|---|
| `01-workspace.png` | the four-panel workspace with an avatar placed on the stage |
| `02-rendered-frame.png` | a frame written by the animation renderer (the same path that feeds the MP4) |
| `03-pose-mode.png` | pose mode, with the rig ready for dragging |

## Adding a screenshot

1. Name it `NN-topic.png`, where `NN` is the next free two-digit number and `topic` is short and lowercase (`04-ai-panel.png`, `05-export-dialog.png`).
2. Capture the application window, not the whole desktop. Close or hide anything unrelated.
3. Use a 16:10 window around 1500×950 for workspace shots. Portrait renders may keep their native size.
4. Keep files under 400 KB. Trim with a lossless or high-quality PNG optimiser; do not convert UI text to JPEG.
5. Reference the file from the README gallery or the relevant document in the same pull request — an unreferenced image is dead weight.

## Capturing on a headless machine

```bash
Xvfb :99 -screen 0 1600x1000x24 &
DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 ./target/release/CA &
sleep 15
ffmpeg -y -f x11grab -video_size 1500x950 -i :99 -frames:v 1 doc/preview/04-example.png
```

## What not to put here

- MP4 or GIF recordings; link a release asset instead.
- Screenshots containing API keys, tokens, personal paths or third-party chat content.
- Images produced by a different application version than the one being documented, unless the caption says so.

## Licensing

Screenshots are part of the repository and covered by the same MIT license. If a screenshot shows third-party artwork you do not own, do not commit it.
