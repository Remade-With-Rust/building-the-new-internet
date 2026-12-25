+++
name = "rusty_exr"
title = "OpenEXR decode and encode in pure Rust: scanline, tiled and multi-part files, every compression, decoded samples bit-identical to OpenEXR C++."
category = "Images, documents and graphics"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/remade_ffmpeg_rs"
version_checked = "0.2.5"
checked = "2026-12-24"
replaces = ["exr", "openexr", "openexr-sys"]
alternative = "`exr` is the established pure-Rust OpenEXR crate; `openexr` binds the C++ library."
caveat = "Not yet: deep data (reported as `Unsupported`), multi-part output, and writing mipmap or ripmap levels. Against OpenEXR, ZIP, PIZ, PXR24 and DWA decode are slower on one thread; read the README's speed list for your compression."

[[measured]]
claim = "Decoded samples bit-identical to OpenEXR C++ 3.5.5 on all 85 non-deep files of the official openexr-images set, on 460 more files OpenEXR wrote in all ten compressions, and on 48 files the `exr` crate wrote."
method = "Sample-by-sample comparison against the reference decoder."
source = "README of rusty_exr 0.2.5 on crates.io, read 2026-12-24"

[[measured]]
claim = "One thread: RLE decode about 2.1x and PIZ on 64x64 tiles 1.3x faster than OpenEXR; ZIP and PIZ 1.12-1.29x slower and PXR24 1.3-1.6x slower; DWA decode 1.7-2.3x behind OpenEXR. Against `exr`, PIZ decode is 1.7-4.5x faster."
method = "Against OpenEXR C++ 3.5.5 and exr 1.74.2 on x86-64 Linux, pinned to one core and with 24 threads; medians on a shared machine whose same-binary noise was up to about 10% per row."
source = "README of rusty_exr 0.2.5 on crates.io, read 2026-12-24"
+++

By default its files are byte-identical to the `exr` crate's for the same image and settings, the lossy codecs included. `EncodeOptions { deflate: Deflate::Fast, .. }` swaps to rusty_zlib for about twice the deflate speed, with different bytes. Every size read from a file is checked against `Limits` before anything is allocated, and hostile input returns an error, never a panic. `Decoder::decode_part_into` writes straight into planes you own. The README has a table for migrating from `exr`. Published from the remade_ffmpeg_rs repository.
