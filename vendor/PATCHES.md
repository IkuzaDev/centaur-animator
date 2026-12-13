# Local dependency fixes

- fdk-aac-sys 0.5.0: build.rs selects the C++ standard library using CARGO_CFG_TARGET_OS, rather than cfg! of the build host. This fixes Linux to Windows MSVC cross-compilation.
- mp4 0.14.0: SLConfigDescriptor writes predefined=2 for ISO MP4 rather than zero, allowing independent AAC demuxers to initialize. Original dependency licenses remain included.

These directories are required by Cargo.toml [patch.crates-io]. Include vendor/ in source distributions.
