+++
name = "rusty_nvpower"
title = "Keeps an NVIDIA GPU at full clocks while your program runs, so a hardware encoder at a light, steady load does not slow down several times."
category = "Media: audio and video"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.1.0"
checked = "2026-12-24"
replaces = []
caveat = "Windows x86-64 only; elsewhere it does nothing. Call `run_helper_if_asked()` first in `main` and set the mode before the first GPU device exists. The setting persists in the driver's profile for your executable's file name: call `remove()` from your uninstaller."

[[measured]]
claim = "2560x1600 H.264 with NVENC at 30 fps: 11.8 ms per frame at 210 MHz with the driver default, 2.8 ms at 2,340 MHz with \"prefer maximum performance\"."
method = "Per-frame encode time after the first seconds, RTX 4060 Laptop, driver 616.64."
source = "README of rusty_nvpower 0.1.0 on crates.io, read 2026-12-24"
+++

It sets the driver's per-application "prefer maximum performance" power mode for the running executable through NVAPI, loaded at run time, with no `-sys` crate. The driver work runs in a short-lived copy of your program, because loading NVAPI into a process moves it to the NVIDIA GPU. It does nothing on battery, never overrides a mode the user chose, needs no administrator rights, and `RUSTY_NVPOWER=off` turns it off. Every call returns a `Result`; none is fatal. Published from the remade_ffmpeg_rs repository.
