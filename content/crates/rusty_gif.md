+++
name = "rusty_gif"
title = "GIF decode and encode with a quantizer chosen per frame by a colour census."
category = "Images, documents and graphics"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_gif"
version_checked = "0.1.3"
checked = "2026-11-28"
replaces = ["gif", "color_quant", "imagequant"]
alternative = "`gif` (image-gif) is the established decoder and encoder; `imagequant` (libimagequant) gives very high quality palettes but is GPL-3.0 or commercial."
caveat = "Check the README for animation support before switching an animated-GIF pipeline."

[[measured]]
claim = "1.5-2.5x faster encode at higher PSNR than FFmpeg 8.1.2's palettegen/paletteuse best path on 8/8 benchmark frames; decode up to 2.5x faster."
method = "Benchmark frames against FFmpeg's best path."
source = "README of rusty_gif 0.1.3 on crates.io, read 2026-11-28"
+++
