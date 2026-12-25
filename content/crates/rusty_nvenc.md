+++
name = "rusty_nvenc"
title = "A pure-Rust front end to NVIDIA's NVENC hardware encoder: H.264, HEVC and AV1 on Linux and Windows, byte-identical to FFmpeg's nvenc encoders."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.7.1"
checked = "2026-12-24"
replaces = ["nvidia-video-codec-sdk", "nvenc"]
alternative = "FFmpeg's `h264_nvenc`, `hevc_nvenc` and `av1_nvenc` are the established route, through C."
caveat = "Needs an NVIDIA GPU and driver (NVENC API 12.1: 530.41.03 or newer on Linux, 531.61 or newer on Windows); nothing falls back to software. AV1 needs an RTX 40 series GPU or later. The API is unstable in 0.x. The driver is NVIDIA's: this crate replaces the C layer above it, not the driver."

[[measured]]
claim = "Native Windows, 1920x1080: 0.59-0.76 of FFmpeg's wall time in every cell but one, and at parity for H.264 P4 with 2 B-frames, where the encoder engine is the limit."
method = "RTX 4060 Laptop, driver 616.64, FFmpeg 9.1; whole process pinned to one logical CPU, arms in rotating order with an FFmpeg-against-FFmpeg null arm; bytes checked equal to FFmpeg's first."
source = "README of rusty_nvenc 0.7.1 on crates.io, read 2026-12-24"
+++

No C headers, no bindgen, no `-sys` crate and no build script: the interface is hand-written `#[repr(C)]` Rust checked against the C header's layout, and the driver libraries are opened at run time. A machine without an NVIDIA GPU builds it, and loading reports a typed error. `unsafe` sits in five private modules behind a safe API, each block with a `// SAFETY:` comment; the library never sets a global allocator.

On Windows, `Encoder::with_d3d11` reads Direct3D 11 textures where they are, with no copy and no CUDA. A program that captures the screen on a laptop with two GPUs should use it: the README measured that creating a CUDA context hides the other GPU's screens from the process. For light, steady loads, see `rusty_nvpower`. Published from the remade_ffmpeg_rs repository.
