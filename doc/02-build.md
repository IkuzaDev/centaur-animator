# Build and installation

## Summary

| Route | Command | Output |
|---|---|---|
| Full build | `cargo build --release` | `target/release/CA`, `CAH`, every harness |
| GUI only | `cargo build --release --bin CA` | `target/release/CA` |
| Headless only | `cargo build --release --bin CAH` | `target/release/CAH` |
| Run the tests | `cargo test --release` | 23 integration suites |

Release builds compile OpenH264 and FDK-AAC from source under `vendor/`, so the first build takes 3–4 minutes. Later builds are incremental and finish well under a minute.

## Linux prerequisites

```bash
sudo apt install build-essential pkg-config cmake nasm \
     libx11-dev libxkbcommon-dev libxcursor-dev libxrandr-dev \
     libxi-dev libgl1-mesa-dev libwayland-dev libasound2-dev
```

| Package | Why |
|---|---|
| `build-essential`, `cmake`, `nasm` | compiling the C/C++ codecs under `vendor/` |
| `libx11`, `libxkbcommon`, `libxcursor`, `libxrandr`, `libxi` | eframe/egui window backend |
| `libgl1-mesa-dev` | OpenGL context for the canvas |
| `libwayland-dev` | Wayland sessions |
| `libasound2-dev` | ALSA for audio preview |

Other distributions use equivalent names (`-devel` on RPM-based systems). `pkg-config` looks for `x11`, `xkbcommon` and `alsa`.

## Windows prerequisites

1. **Rust MSVC**: install from [rustup.rs](https://rustup.rs) and pick `x86_64-pc-windows-msvc`.
2. **Visual Studio Build Tools** with the "Desktop development with C++" workload — this provides `cl.exe`, the Windows SDK and `link.exe`.
3. **CMake** and **NASM** on `PATH`.

```powershell
cargo build --release
.\target\release\CA.exe
```

The resulting binary needs **no** external FFmpeg, Python or Edge TTS. Codecs and muxing are inside the binary.

## Cross-building Windows from Linux

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Requires `clang`/`lld` and the MSVC headers that `cargo-xwin` provisions. Output: `target/x86_64-pc-windows-msvc/release/CA.exe`.

## Codecs under `vendor/`

| Directory | Contents | License |
|---|---|---|
| `vendor/mp4` | local `mp4box` crate, MP4 container writing | `licenses/MP4-LICENSE.txt` |
| `vendor/fdk-aac-sys` | FDK-AAC bindings for AAC encoding | `licenses/FDK-AAC-*` |
| OpenH264 | pulled via `openh264-sys2`, built from source | `licenses/OpenH264-LICENSE.txt` |

`vendor/PATCHES.md` records local changes against upstream crates. Read it before bumping an upstream version — some patches have to travel with the update.

Binary distributions must ship `licenses/` together with each codec's license text. This is not a formality: FDK-AAC and OpenH264 both carry their own distribution conditions.

## Fonts

Three fonts are embedded from `assets/fonts/`:

| File | Used for |
|---|---|
| `Jost*.ttf` | UI text and primary captions |
| `AlfaSlabOne-Regular.ttf` | heavy titles |
| `OleoScript-Regular.ttf` | decorative accents |

SIL OFL 1.1, with texts in `assets/fonts/OFL-*.txt`. Adding a font means updating `src/core/text.rs` (the `JOST`, `SLAB`, `OLEO` constants) and shipping its license file.

## Presets and user data

Presets are resolved in order:

1. `$ANIM_STUDIO_PRESETS` (when set)
2. `presets/` next to the executable — the portable package layout
3. The OS configuration folder:
   - Linux: `~/.config/anim-studio/presets`
   - Windows: `%APPDATA%\anim-studio\presets`

Default presets are created on first run. File names are sanitised (`safe_stem`), so `../../etc/passwd` becomes `etc_passwd` inside the preset folder.

AI connection settings, chat memory and the dub audio cache also live in the configuration folder, separate from project files.

## Verifying the build

```bash
cargo build --release --bin CA --bin CAH
cargo test --release
./target/release/CAH --out /tmp/check.mp4 --preview /tmp/check.png
```

What must be true:

- `CA` and `CAH` exist in `target/release/`.
- `cargo test --release` exits 0.
- `/tmp/check.mp4` plays and is not zero bytes.
- `/tmp/check.png` shows the first frame, not a blank canvas.

## Frequently failing builds

| Symptom | Cause | Action |
|---|---|---|
| `pkg-config` cannot find `alsa` | `libasound2-dev` missing | install the dev package |
| `error: linking with cc failed` on Wayland | `libwayland-dev` missing | install it |
| `cmake: command not found` while building `fdk-aac-sys` | CMake missing | `apt install cmake` |
| `nasm: command not found` while building OpenH264 | NASM missing | `apt install nasm` |
| Full rebuild every time | `target/` was cleaned or features changed | keep the incremental cache |
| `E0463` (crate not found) | wrong target triple | check `rustup target list --installed` |

## Repository `.gitignore`

```text
target/
*.mp4
*.srt
presets/
!preview.png
!doc/**/*.png
```

`*.png` is no longer ignored: `preview.png` and the screenshots in `doc/preview/` are part of the documentation. `Cargo.lock` is **not** ignored either — this is an application, not a library, so dependency versions must stay pinned.
