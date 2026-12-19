# The house crate catalogue

<!-- Generated from content/ by `UPDATE_GENERATED=1 cargo test`. Edit the source file, not this one. -->

Every crate here is public: published on crates.io, or a public repository under github.com/Remade-With-Rust used by release tag. Add crates with `cargo add <name>` so you get today's version; versions below are what crates.io served on the date checked, kept as a record, not a pin.

**Fit**: `good` = does the job of what it replaces for most users today; `partial` = the common case, check the README for the rest; `not-yet` = do not switch yet.

`newinternet swap` reads this catalogue and suggests replacements for the dependencies a project already has.

## AI: speech, vision, OCR

### `emptyhand-cli` (good fit)

Emptyhand: an AI agent harness in one binary. One bash tool, a short prompt, and the model manages its own context.

- **Fit:** good
- **Status:** published (0.5.1 on 2026-12-19)
- **Link:** https://crates.io/crates/emptyhand-cli
- **Measured:** 6.84x faster wall time than the reference Python harness, about 6 ms to start, and 20.7 MB peak memory against 33.8 MB. *Method:* 62 scripted sessions, 620 paired runs. This is the harness alone; on long tasks the model's own time dominates. *Source:* README of emptyhand, read 2026-12-19
- **The established alternative:** Claude Code, Codex and Cursor are established agents with plan modes and approval prompts, which Emptyhand leaves out on purpose.
- **Before you rely on it:** It has no approval prompt: the model runs shell commands as you, so give it a folder or container you can afford to lose. Its success rate with frontier models has not been measured yet.

### `ffai-argus` (partial fit)

Vision-language captioning and video understanding (SmolVLM on candle) (Argus).

- **Fit:** partial
- **Status:** published (0.10.2 on 2026-11-28)
- **Link:** https://crates.io/crates/ffai-argus
- **Measured:** Captions byte-identical to the reference implementation; end to end it runs 1.20x slower than PyTorch. *Method:* Stage-by-stage timing against the PyTorch reference. *Source:* README of ffai-argus 0.10.2 on crates.io, read 2026-11-28
- **The established alternative:** PyTorch with Hugging Face transformers is the reference and is faster.
- **Before you rely on it:** These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-argus-wasm` runs it in a browser.

### `ffai-carmenta` (partial fit)

OCR for documents, screens and live frames (Carmenta).

- **Fit:** partial
- **Status:** published (0.14.1 on 2026-11-28)
- **Link:** https://crates.io/crates/ffai-carmenta
- **Stands in for:** `tesseract`, `leptess`, `ocrs`
- **Measured:** On real-photo crops, 1.5% character error rate where PaddleOCR's own recognizer reads 3.0%, and 2.6x faster (the craft-parseq engine). *Method:* The README's per-engine table. *Source:* README of ffai-carmenta 0.14.1 on crates.io, read 2026-11-28
- **The established alternative:** Tesseract (C++) is the established open OCR engine; `ocrs` is a pure-Rust OCR crate.
- **Before you rely on it:** These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-carmenta-wasm` runs it in a browser.

### `ffai-core` (partial fit)

FFAI's shared types, engine traits and registry: the base every FFAI engine plugs into.

- **Fit:** partial
- **Status:** published (0.9.2 on 2026-11-28)
- **Link:** https://crates.io/crates/ffai-core
- **Before you rely on it:** These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none.

FFAI is pure-Rust OCR, speech, detection and vision-language, with no Python runtime and no ONNX Runtime. Add `ffai-core` and only the engines you use. Also published: `ffai-media` (ingest and egress on remade-ffmpeg), `ffai-models` (weight manifests and cache, licences surfaced), `ffai-cli` (the `ffai` binary) and `ffai-bench` (compare an engine with its reference).

### `ffai-diana` (partial fit)

Object detection (YOLO26 on candle) with ByteTrack tracking (Diana).

- **Fit:** partial
- **Status:** published (0.11.2 on 2026-11-28)
- **Link:** https://crates.io/crates/ffai-diana
- **Stands in for:** `ort`, `onnxruntime`
- **Measured:** 1.069x the wall-clock speed of Ultralytics at 1080p (Diana ahead in 25 of 32 paired runs), using 0.4x Ultralytics' memory and 0.75x ONNX Runtime's. *Method:* Solo ABBA passes, median of 60 frames per pass, z = +3.18. *Source:* README of ffai-diana 0.11.2 on crates.io, read 2026-11-28
- **The established alternative:** Ultralytics on PyTorch, or ONNX Runtime through the `ort` crate, are the established ways to run YOLO.
- **Before you rely on it:** These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-wasm` runs it in a browser.

### `ffai-mercury` (partial fit)

Speech recognition (Whisper-class) and text-to-speech (VITS/Piper-class) (Mercury).

- **Fit:** partial
- **Status:** published (1.2.2 on 2026-11-28)
- **Link:** https://crates.io/crates/ffai-mercury
- **Stands in for:** `whisper-rs`, `whisper-rs-sys`
- **Measured:** Whisper tiny.en: 6.39% WER at 19.9x real time; base 5.16% at 8.3x; small 3.05% at 4.2x (LibriSpeech test-clean). *Method:* Word error rate on test-clean with the speed it ran at. *Source:* README of ffai-mercury 1.2.2 on crates.io, read 2026-11-28
- **The established alternative:** `whisper-rs` binds whisper.cpp (C++), the most used local Whisper runtime.
- **Before you rely on it:** These run on candle. Native candle builds have pulled a C regex engine (onig_sys) through the `tokenizers` crate; run `newinternet check` on your build rather than assuming none. `ffai-mercury-wasm` runs speech recognition in a browser.

### `mylodon` (partial fit)

Mylodon: a GGUF model server for NVIDIA cards with an OpenAI-compatible API. No C toolchain, Python or CUDA toolkit to build it.

- **Fit:** partial
- **Status:** git
- **Link:** https://github.com/Remade-With-Rust/mylodon
- **Measured:** Qwen3-4B Q4_K_M against llama.cpp: 0.96x its speed for one chat, 0.98x at 4 chats and level at 16. A 512-token prompt's first token takes 1.57x as long. *Method:* One laptop with an RTX 4060 (8 GB), same model file, prompts and limits, medians of 5 to 15 runs. Measured on v0.1.0; about half the tests were disturbed, mostly by heat, on both sides. *Source:* README of mylodon, read 2026-12-19
- **Measured:** Answers level with llama.cpp on GSM8K (170 of 200 each on Qwen3-4B), and 300 of 300 JSON-schema replies valid on every model. *Method:* Same run as above. *Source:* README of mylodon, read 2026-12-19
- **The established alternative:** llama.cpp is the established server. It runs on far more hardware, uses less card memory and starts long prompts sooner.
- **Before you rely on it:** Not on crates.io. Install from the newest release tag: `cargo install --git https://github.com/Remade-With-Rust/mylodon --tag vX.Y.Z --locked mylodon-serve`. It needs an NVIDIA RTX 30 or 40 class card.

## Devices and firmware (ESP32, FreeRTOS)

### `rusty_esp_arduino` (not yet)

An Arduino-shaped facade (setup/loop, wifi::begin, cam::grab) over the ESP32 crates.

- **Fit:** not-yet
- **Status:** published (0.1.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_arduino
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_audio` (partial fit)

ESP-ADF / esp_codec_dev remade: I2S/PDM capture and playback, a fixed-block audio pipeline, codec-chip drivers.

- **Fit:** partial
- **Status:** published (0.1.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_audio
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_core` (partial fit)

Shared no_std types for the ESP32 family: borrowed media frames, PCM blocks, timestamps, a signed capability manifest, and the clock, RNG and key-value seams.

- **Fit:** partial
- **Status:** published (0.1.5 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_core
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_dsp` (partial fit)

ESP-DSP remade: pixel conversions, PCM reductions, H.264 block costs; every SIMD kernel checked against a scalar one.

- **Fit:** partial
- **Status:** published (0.1.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_dsp
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_image` (partial fit)

esp32-camera / esp_jpeg remade: sensor bring-up as data, DMA frame pools, pixel ops, JPEG and PNG through the house codecs.

- **Fit:** partial
- **Status:** published (0.1.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_image
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_iroh` (partial fit)

The mesh on the chip: an iroh endpoint on ESP32 (std/ESP-IDF), a host client, and a bridge for no_std nodes.

- **Fit:** partial
- **Status:** published (0.1.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_iroh
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_mid` (partial fit)

mID on the chip: a device DID with its key at rest in encrypted NVS/eFuse, signed assertions, capability checks and owner adoption.

- **Fit:** partial
- **Status:** published (0.1.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_mid
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_signal` (partial fit)

Radio applications: Wi-Fi CSI presence sensing, LoRa point-to-point, BLE provisioning, ESP-NOW framing.

- **Fit:** partial
- **Status:** published (0.3.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_signal
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_esp_video` (partial fit)

esp_video / esp_h264 / CameraWebServer remade: MJPEG and H.264 encode, RTP and MJPEG-over-HTTP packetizers.

- **Fit:** partial
- **Status:** published (0.1.6 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_esp_video
- **Before you rely on it:** Young (0.1-0.3). Build for your chip's target; Xtensa chips need the esp toolchain.

### `rusty_rtos-capi` (partial fit)

The FreeRTOS C API over the Rust kernel, with FreeRTOS.h-compatible headers, so existing C programs relink.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos-capi
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_backoff` (partial fit)

backoffAlgorithm remade: exponential backoff with jitter for network retries.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_backoff
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_heap` (partial fit)

FreeRTOS heap_1 / heap_4 / heap_5 remade behind a Heap seam, with static allocation first-class.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_heap
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_json` (partial fit)

coreJSON remade: a strict validator and query-by-path search, zero allocation.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_json
- **Measured:** 318/318 JSONTestSuite files and 2,124 queries agree with the C library. *Method:* Differential test against coreJSON. *Source:* crates.io description of rusty_rtos_json 0.2.1, read 2026-11-28
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_kernel` (partial fit)

FreeRTOS-Kernel remade: the preemptive scheduler, queues, semaphores, mutexes with priority inheritance, timers, event groups, stream buffers.

- **Fit:** partial
- **Status:** published (0.3.4 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_kernel
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_mqtt` (partial fit)

coreMQTT remade: a complete MQTT 5 client with the QoS 1 and 2 state machines.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_mqtt
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_port` (partial fit)

The FreeRTOS ports remade: a deterministic simulation port, the Posix host port, and Cortex-M, RISC-V and Xtensa (the only crates in the family with fenced unsafe).

- **Fit:** partial
- **Status:** published (0.3.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_port
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

### `rusty_rtos_sntp` (partial fit)

coreSNTP remade: the SNTPv4 packet codec and clock arithmetic, including the 2036 wrap; integer-only, no allocation.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_rtos_sntp
- **Before you rely on it:** Young (0.2-0.3). The family's umbrella repository is Remade-With-Rust/kairos.

## Forks used by [patch]

### `russh (fork)` (not yet)

The russh SSH client and server with a pure-Rust RustCrypto backend: no ring, no aws-lc, no C.

- **Fit:** not-yet
- **Status:** git
- **Link:** https://github.com/Remade-With-Rust/russh
- **Stands in for:** `ssh2`, `libssh2-sys`
- **The established alternative:** Upstream `russh` is the established pure-Rust SSH library (its default crypto backends use C-built crates).
- **Before you rely on it:** The work is on branch `rustcrypto-backend` and has no release tag; the playbook's git-at-a-tag rule cannot be met yet.

### `tokenizers (fork)` (not yet)

Hugging Face tokenizers with Oniguruma swapped for rusty_expressions, so a tokenizer builds for wasm32 with no C.

- **Fit:** not-yet
- **Status:** git
- **Link:** https://github.com/Remade-With-Rust/tokenizers
- **Before you rely on it:** No house release tag yet (the tags in the repository are upstream's). Until one exists, a `rev` pin needs a stated reason.

## Identity and sign-in

### `mata-cap` (partial fit)

One capability model (Capability, Caller, authorize) so every service gates access the same way, for people and for AI agents.

- **Fit:** partial
- **Status:** published (0.2.0 on 2026-11-28)
- **Link:** https://crates.io/crates/mata-cap
- **Before you rely on it:** Young (0.2); it is the shared foundation of MATA's own control-plane tools and may move.

### `mata-identity` (partial fit)

User-owned identity keypairs: the did:mata root a wallet holds.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/mata-identity

### `mata-sign` (partial fit)

Sign any content as a did:mata identity, verifiable offline by anyone; reuses mid-verify's four checks for documents and posts.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/mata-sign

### `mid-signin` (partial fit)

A drop-in website sign-in kit around mid-verify: single-use nonces, first-sight anchoring, rollback detection, and ready-made axum routes.

- **Fit:** partial
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/mid-signin
- **Before you rely on it:** Young (0.2). Pulls axum and the mid-verify dependency tree, including the C-built ring noted on mid-verify.

Use it when your server is axum and you want the stateful parts of sign-in done for you. If you want to own those parts, use `mid-verify` directly; the lesson does that, so you can see each step.

### `mid-verify` (good fit)

Verify a "Sign in with mID" token on your server, entirely locally: no network call, no identity provider, no password table.

- **Fit:** good
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/mid-verify
- **Stands in for:** `jsonwebtoken`, `openidconnect`, `oauth2`
- **The established alternative:** If you need to accept accounts from Google, GitHub or a company directory, OAuth/OpenID Connect (the `openidconnect` and `oauth2` crates) is the established way and mID does not replace it; mID is for identities your users hold themselves.
- **Before you rely on it:** As of 0.2.1 it depends on mid-issuer and kms-client, which pull reqwest, rustls and ring, so a C compiler is still needed to build it; `newinternet check` reports this as a known upstream issue. Call `check_rollback` on every sign-in and pin `expected_audience` to your exact origin.

The relying-party half of mID. It runs four checks on a token: the genesis self-signature (the DID *is* the public key), the roster chain, head-roster membership of the signing device, and the ES256 signature with audience, nonce, issue time and expiry. Your server stores three small things per user: the nonce it issued (single use), the genesis hash it saw first, and the highest roster version seen.

Related crates from the same repository: `mid-issuer` (the wallet side that mints tokens), `mid-types` (the wire types), `mid-signer` (the device-signing seam), `kms-client` / `kms-verifier` / `kms-types` (sovereign-auth envelopes). Lesson: `newinternet learn show sign-in-01`.

## Images, documents and graphics

### `rusty_av2f` (not yet)

AV2F: an experimental still-image container for AV2, shaped like AVIF.

- **Fit:** not-yet
- **Status:** published (0.2.5 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_av2f
- **Before you rely on it:** Experimental and not an AOM standard; files may not open anywhere else.

### `rusty_dds` (partial fit)

DDS textures: zero-copy container parsing, BC1-BC7 and BC6H decode and encode, GPU upload plans.

- **Fit:** partial
- **Status:** published (0.11.6 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_dds
- **Stands in for:** `ddsfile`, `image_dds`, `intel_tex_2`
- **The established alternative:** Microsoft's DirectXTex (C++) was faster per core on some BC1 cases in the README's comparison; this crate traded speed for quality there.

### `rusty_gif` (good fit)

GIF decode and encode with a quantizer chosen per frame by a colour census.

- **Fit:** good
- **Status:** published (0.1.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_gif
- **Stands in for:** `gif`, `color_quant`, `imagequant`
- **Measured:** 1.5-2.5x faster encode at higher PSNR than FFmpeg 8.1.2's palettegen/paletteuse best path on 8/8 benchmark frames; decode up to 2.5x faster. *Method:* Benchmark frames against FFmpeg's best path. *Source:* README of rusty_gif 0.1.3 on crates.io, read 2026-11-28
- **The established alternative:** `gif` (image-gif) is the established decoder and encoder; `imagequant` (libimagequant) gives very high quality palettes but is GPL-3.0 or commercial.
- **Before you rely on it:** Check the README for animation support before switching an animated-GIF pipeline.

### `rusty_icc` (partial fit)

ICC colour management: v2/v4 profiles, matrix-shaper and LUT transforms, four intents, black-point compensation, soft-proofing.

- **Fit:** partial
- **Status:** published (0.1.7 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_icc
- **Stands in for:** `lcms2`, `lcms2-sys`, `qcms`
- **Measured:** 1.15x faster than lcms2 on 16-bit matrix-shaper transforms; lcms2 is faster in four cases, including 8-bit matrix-shaper by 2.6x. *Method:* Paired runs (20/21) against lcms2 at matched flags. *Source:* README of rusty_icc 0.1.7 on crates.io, read 2026-11-28
- **The established alternative:** lcms2 (C) is the reference and is faster for 8-bit matrix-shaper work; `qcms` is Firefox's smaller Rust CMS.

### `rusty_image` (good fit)

The small formats: BMP (including clipboard DIBs), TGA, Radiance HDR, ICO/CUR, PNM/PAM and QOI, decode and encode.

- **Fit:** good
- **Status:** published (0.1.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_image
- **Stands in for:** `bmp`, `qoi`, `ico`
- **Measured:** Pixel-exact against the `image` crate; faster than every C engine it was measured against at BMP decode, RLE32 TGA decode, 16-bit PNM decode, and BMP, TGA and PPM encode. *Method:* The README's per-format speed tables. *Source:* README of rusty_image 0.1.3 on crates.io, read 2026-11-28
- **The established alternative:** The `image` crate covers these formats in one dependency.

### `rusty_jbig2` (good fit)

JBIG2 decode (the PDF JBIG2Decode filter): generic, refinement, text and halftone regions; arithmetic, Huffman and MMR.

- **Fit:** good
- **Status:** published (0.1.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_jbig2
- **Stands in for:** `jbig2dec`
- **Measured:** 111/111 SerenityOS suite files, 158/158 of hayro-jbig2's valid streams, 9/9 jbig2enc pages against jbig2dec, and 2400/2400 random images from a specification-written encoder decode exactly. *Method:* Reference-image comparison per suite. *Source:* README of rusty_jbig2 0.1.1 on crates.io, read 2026-11-28
- **Before you rely on it:** Decode only; colour extensions return `Unsupported`.

### `rusty_jpeg` (good fit)

JPEG/MJPEG decode and encode: baseline and progressive, AVX2/NEON kernels, no_std + alloc for ESP32-class chips.

- **Fit:** good
- **Status:** published (0.5.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_jpeg
- **Stands in for:** `jpeg-decoder`, `zune-jpeg`, `mozjpeg`, `mozjpeg-sys`, `turbojpeg`
- **Measured:** Decode 1.17-1.42x faster than zune-jpeg 0.5.15 at 3840x2400 (1.41-1.42x on progressive). *Method:* Minimum ms per decode, measured independently by a downstream team. *Source:* README of rusty_jpeg 0.5.0 on crates.io, read 2026-11-28
- **The established alternative:** `zune-jpeg` is the established fast pure-Rust decoder (used by `image`); libjpeg-turbo (C) is the usual reference.

### `rusty_jpx` (good fit)

JPEG 2000 decode: J2K codestreams and JP2/JPX files, including the PDF JPXDecode filter.

- **Fit:** good
- **Status:** published (0.1.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_jpx
- **Stands in for:** `openjpeg-sys`, `jpeg2k`
- **Measured:** Reversible 5/3 output exact against OpenJPEG; one thread at 0.61-0.84 of OpenJPEG 2.5.4's decode time (faster). *Method:* In-process decode, one thread each, ratio of minima, 12 pairs per image. *Source:* README of rusty_jpx 0.1.1 on crates.io, read 2026-11-28
- **The established alternative:** OpenJPEG (C) is the reference implementation.
- **Before you rely on it:** Decode only. Refuses HTJ2K and Part 2 extensions with an error.

### `rusty_pdf_core` (partial fit)

PDF reading, decryption, editing and saving (lopdf's job): xref repair, every stream filter wired to the house image crates, text extraction.

- **Fit:** partial
- **Status:** published (0.2.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_pdf_core
- **Stands in for:** `lopdf`, `pdf`
- **The established alternative:** `lopdf` is the established crate for the same job.
- **Before you rely on it:** `cargo add rusty_pdf` installs a stranger's crate; ours is `rusty_pdf_core`. Young (0.2); a renderer and a writer are planned in the same repository and not released.

### `rusty_png` (good fit)

PNG decode and encode, a performance fork of image-png.

- **Fit:** good
- **Status:** published (0.3.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_png
- **Stands in for:** `png`, `lodepng`, `libpng-sys`
- **Measured:** Against FFmpeg: decode 2.55-2.89x faster per core (median 2.60x); multi-core encode 2.11-3.06x faster and 0.1-0.2% smaller; per core at matched filter and size, encode is 0.94-1.05x (parity). *Method:* CLIC validation photos, Derf frames and real graphics; per-core and wall-clock arms reported separately. *Source:* README of rusty_png 0.3.2 on crates.io, read 2026-11-28
- **The established alternative:** `png` (image-png) is the established pure-Rust crate this forks; it is what the `image` crate uses.

### `rusty_raster` (partial fit)

A 2D rasteriser with a tiny-skia-shaped API: anti-aliased fill and stroke, dashes, gradients, patterns, masks, blend modes.

- **Fit:** partial
- **Status:** published (0.1.7 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_raster
- **Stands in for:** `tiny-skia`, `raqote`
- **Measured:** tiny-skia takes a median 0.582x this crate's time over a 645-scene corpus (tiny-skia is faster; it uses SSE2 intrinsics). *Method:* Both in one process, pinned, ABBA rounds, 20 rounds x 6 repetitions, null arm 1.014. *Source:* README of rusty_raster 0.1.7 on crates.io, read 2026-11-28
- **The established alternative:** `tiny-skia` is faster today and widely used.

### `rusty_svgtree` (good fit)

SVG parse and render: a usvg-style render tree with CSS, gradients, masks, filters and text through a font provider.

- **Fit:** good
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_svgtree
- **Stands in for:** `usvg`, `resvg`
- **Measured:** Output byte-identical to its 0.1.0 on 1,255 real SVGs and all 1,695 files of the resvg v0.45.1 test suite; speed against resvg 0.48.1 is reported per workload (about parity on UI icons). *Method:* Instruction-count pass, then timing against resvg per workload. *Source:* README of rusty_svgtree 0.2.1 on crates.io, read 2026-11-28
- **The established alternative:** `resvg`/`usvg` are the established, very complete SVG renderer this mirrors.

### `rusty_tiff` (good fit)

TIFF and BigTIFF decode and encode: strips, tiles, LZW/Deflate/PackBits, CCITT G3/G4, JPEG-in-TIFF, floats, multipage.

- **Fit:** good
- **Status:** published (0.1.11 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_tiff
- **Stands in for:** `tiff`, `libtiff-sys`
- **Measured:** Decoded samples byte-identical to image-tiff 0.11.3 across its test corpus, and it reads files image-tiff cannot. *Method:* `cargo test -p rusty_tiff --release` against image-tiff as a dev-only oracle. *Source:* README of rusty_tiff 0.1.11 on crates.io, read 2026-11-28
- **The established alternative:** `tiff` (image-tiff) is the established crate and what `image` uses.
- **Before you rely on it:** Takes a `Limits` (memory and work bounds) for untrusted input; use it.

### `rusty_webp` (good fit)

WebP decode and encode, a performance and feature fork of image-webp.

- **Fit:** good
- **Status:** published (0.2.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_webp
- **Stands in for:** `image-webp`, `webp`, `libwebp-sys`
- **Measured:** Lossy decode 1.24-1.29x and lossless decode about 2.15x faster than FFmpeg at 8K, bit-exact; lossless encode 1.6-2.8x faster than libwebp's default effort (m4), with files 4-13% larger on photos. *Method:* Pinned single core, child CPU time, ABBA pairs N=21-31, null-arm floor 5% or less (measured on 0.1). *Source:* README of rusty_webp 0.2.3 on crates.io, read 2026-11-28
- **The established alternative:** `image-webp` is the established pure-Rust crate this forks; libwebp is the reference and makes smaller lossless files.

## Media: audio and video

### `remade-ffmpeg` (partial fit)

Decode, encode, transcode, mux and probe audio and video in Rust, with no FFmpeg C libraries (the library is named `rff` in code).

- **Fit:** partial
- **Status:** published (0.9.7 on 2026-11-28)
- **Link:** https://crates.io/crates/remade-ffmpeg
- **Stands in for:** `ffmpeg-next`, `ffmpeg-sys-next`, `ffmpeg-the-third`, `rsmpeg`, `gstreamer`
- **The established alternative:** `ffmpeg-next` binds the real FFmpeg C libraries and covers far more codecs and filters. remade-ffmpeg covers a subset, written in Rust; check its codec table before you switch.
- **Before you rely on it:** Add it with `cargo add remade-ffmpeg`, never `cargo add rff` (a stranger's crate). The AV1/AVIF paths enable hand-written assembly by default, which needs `nasm` to build; turn that feature off for a build with no non-Rust toolchain (slower AV1, same output).

Code says `use rff::...`. The facade re-exports the core, codec and format crates and builds a wired `Engine`; the whole `rff-codec-*` / `rff-format-*` family is published and releases as one set. Take a single codec crate when you only need one format.

### `rff-cli` (partial fit)

`ffmpeg` and `ffprobe` command-line tools built on remade-ffmpeg (install with `cargo install rff-cli`).

- **Fit:** partial
- **Status:** published (0.4.26 on 2026-11-28)
- **Link:** https://crates.io/crates/rff-cli
- **Before you rely on it:** The default build uses nasm for the AV1 assembly; `cargo install rff-cli --no-default-features` needs only Rust, and its AV1/AVIF encode is then about 3x slower and decode 1.5-3x slower, with byte-identical output (from its README).

### `rusty-opus` (good fit)

Opus encode and decode (RFC 6716): SILK, CELT and hybrid, SIMD-accelerated, no dependencies.

- **Fit:** good
- **Status:** published (1.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty-opus
- **Stands in for:** `opus`, `audiopus`, `audiopus_sys`, `magnum-opus`
- **Measured:** Bit-exact on all 12 official RFC 6716 / RFC 8251 decoder test vectors; libopus quality at up to 1.6x its single-thread encode speed. *Method:* Official conformance vectors; single-thread encode timing per the README. *Source:* README of rusty-opus 1.2.1 on crates.io, read 2026-11-28
- **The established alternative:** The `opus` crate binds libopus, the reference implementation.

### `rusty_aac` (good fit)

AAC decode (LC, Main, LTP, HE-AAC v1/v2, ER LD/ELD) and encode, in pure Rust.

- **Fit:** good
- **Status:** published (2.3.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_aac
- **Stands in for:** `fdk-aac`, `fdk-aac-sys`
- **Measured:** The encoder runs 3-8x faster than FFmpeg's. *Method:* Best of 5 interleaved runs, measured at 0.5.0 (later releases are faster). *Source:* README of rusty_aac 2.3.0 on crates.io, read 2026-11-28
- **The established alternative:** `symphonia` decodes AAC-LC in pure Rust and is widely used. For encode quality, compare with FFmpeg's encoder at your bitrate and channel layout.
- **Before you rely on it:** Encoder quality against FFmpeg depends on bitrate and channel layout; read the README's quality table for your case.

### `rusty_av1d` (good fit)

AV1 decode: a fork of rav1d (the Rust port of dav1d) with a pure-Rust, no-assembly build path; output bit-exact with dav1d.

- **Fit:** good
- **Status:** published (1.3.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_av1d
- **Stands in for:** `dav1d`, `dav1d-sys`
- **The established alternative:** `rav1d` upstream and dav1d (C) are the established decoders this fork tracks.
- **Before you rely on it:** `rusty-av1-toolkit` is the repository, not a crate; add `rusty_av1d`.

### `rusty_av1e` (good fit)

AV1 encode: a performance fork of rav1e with a no-assembly build path; default output byte-identical to stock rav1e.

- **Fit:** good
- **Status:** published (0.8.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_av1e
- **Stands in for:** `rav1e`
- **Measured:** Default encode byte-identical to stock rav1e and 1.08-1.18x faster than rav1e 0.8.0 single-threaded (paired medians 1.12-1.16x). *Method:* Paired single-thread runs after an instruction-count campaign (status 2026-11-09, 0.8.1). *Source:* README of rusty_av1e 0.8.2 on crates.io, read 2026-11-28
- **The established alternative:** `rav1e` upstream is the established Rust AV1 encoder; SVT-AV1 (C) is much faster at its speed presets.

### `rusty_av2d` (partial fit)

AV2 decode, byte-identical to the AVM reference decoder across a 69-clip conformance corpus.

- **Fit:** partial
- **Status:** published (0.3.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_av2d
- **Measured:** Byte-identical to the AVM reference decoder across a 69-clip corpus. *Method:* Decoded-output comparison per clip. *Source:* README of rusty_av2d 0.3.1 on crates.io, read 2026-11-28
- **Before you rely on it:** AV2 is still being standardised; the reference is AOM's research decoder (AVM), so streams may change.

### `rusty_flac` (good fit)

FLAC encode and decode, lossless both ways, in pure Rust.

- **Fit:** good
- **Status:** published (0.5.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_flac
- **Stands in for:** `libflac-sys`, `flac-bound`, `claxon`
- **Measured:** Encodes 17% and decodes 23% faster than FFmpeg, with smaller files on every benchmarked content class; FFmpeg decodes its output bit-exact and it decodes FFmpeg's bit-exact. *Method:* The README's benchmark across content classes. *Source:* README of rusty_flac 0.5.2 on crates.io, read 2026-11-28
- **The established alternative:** `claxon` is an established pure-Rust FLAC decoder; `symphonia` also decodes FLAC.

### `rusty_h264` (partial fit)

H.264 encode and decode (x264 remade), aimed at embedded use: the decoder is bit-exact against Cisco openh264.

- **Fit:** partial
- **Status:** published (0.17.4 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_h264
- **Stands in for:** `openh264`, `openh264-sys2`, `x264`, `x264-sys`
- **Measured:** Decoder bit-exact against Cisco's h264dec over openh264's conformance corpus (Baseline, B-slices, most of High profile with CAVLC); encoder output decodes bit-exact in FFmpeg. *Method:* Conformance corpus comparison. *Source:* README of rusty_h264 0.17.4 on crates.io, read 2026-11-28
- **The established alternative:** The `openh264` crate binds Cisco's library and covers Constrained Baseline well.
- **Before you rely on it:** High profile is partly covered (CAVLC); check the README's feature list against your streams.

### `rusty_h265` (partial fit)

HEVC / H.265 decode, written from the ITU-T specification, no C or FFI.

- **Fit:** partial
- **Status:** published (0.7.4 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_h265
- **Stands in for:** `libde265-sys`
- **Measured:** On its benchmark clips it runs at 0.82-0.86x FFmpeg's speed overall; weighted-prediction streams run 1.37x faster than FFmpeg, and deblocking-heavy and 10-bit content is at parity. *Method:* Paired runs (15-21 pairs) with an FFmpeg-against-itself null arm of 0.95x. *Source:* README of rusty_h265 0.7.4 on crates.io, read 2026-11-28
- **The established alternative:** FFmpeg's HEVC decoder is faster on most content today, and the README says so.
- **Before you rely on it:** Decode only.

### `rusty_mp3` (good fit)

MP3 decode (bit-exact against FFmpeg; MP1/MP2 too) and encode, in pure Rust. 1.x after a hardening audit.

- **Fit:** good
- **Status:** published (1.2.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_mp3
- **Stands in for:** `minimp3`, `mp3lame-sys`, `lame`
- **Measured:** On one x86-64 core, decode runs at about 800x real time and encode at about 120x; the decoder is 1.24x faster than FFmpeg's. *Method:* One core; see the README's method section. *Source:* README of rusty_mp3 1.2.2 on crates.io, read 2026-11-28
- **The established alternative:** `symphonia` is the established pure-Rust decoder if you only need to read MP3. LAME is the reference encoder; compare encoder output on your material.

### `rusty_vorbis` (partial fit)

Vorbis encode (psychoacoustic floor fit, coupling, rate-distortion residue VQ) and a fast decoder.

- **Fit:** partial
- **Status:** published (0.1.5 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_vorbis
- **Stands in for:** `vorbis`, `vorbis-sys`, `vorbis_rs`, `lewton`
- **Measured:** About 5.3x faster than libvorbis wall-clock on stereo music, from frame-parallel encode on 24 cores; single-threaded it is about 1.4x behind libvorbis. *Method:* Wall clock on stereo music; libvorbis is single-threaded per stream. *Source:* README of rusty_vorbis 0.1.5 on crates.io, read 2026-11-28
- **The established alternative:** `lewton` is the established pure-Rust Vorbis decoder (this crate's encoder was built against it). libvorbis remains the reference encoder.
- **Before you rely on it:** Young (0.1). Packets decode in ffmpeg and lewton.

### `rusty_vp9` (partial fit)

VP9 decode (bit-exact on all 315 libvpx conformance vectors) and encode.

- **Fit:** partial
- **Status:** published (0.3.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_vp9
- **Stands in for:** `vpx`, `vpx-sys`, `env-libvpx-sys`
- **Measured:** Decoder bit-exact against all 315 official libvpx conformance vectors. *Method:* Official conformance vectors. *Source:* README of rusty_vp9 0.3.0 on crates.io, read 2026-11-28
- **The established alternative:** libvpx (through `vpx-sys` bindings) is faster today; the README says this crate is currently slower than libvpx single-thread.
- **Before you rely on it:** Slower than libvpx single-threaded.

## Storage

### `rusty_erasure` (good fit)

Reed-Solomon erasure coding (Intel ISA-L remade): encode, update and recover shards, plus RAID-6 P+Q; SIMD up to GFNI, wasm-ready.

- **Fit:** good
- **Status:** published (0.4.4 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_erasure
- **Stands in for:** `reed-solomon-erasure`, `reed-solomon-simd`
- **Measured:** Byte-identical to ISA-L; encode 1.09-1.64x and recovery 1.22-1.26x the speed of ISA-L's hand-written AVX2-GFNI assembly. *Method:* Pinned, interleaved runs on the same machine, per corpus cell. *Source:* README of rusty_erasure 0.4.4 on crates.io, read 2026-11-28
- **The established alternative:** `reed-solomon-simd` is an established pure-Rust Reed-Solomon crate with a different API.
- **Before you rely on it:** If you are storing data, use SpaceDB's durability layer, which already places and repairs shards on top of this.

### `spacedb-sdk` (good fit)

SpaceDB: a local-first, CRDT-native database. Open a replica on the device, declare each field's merge type and consistency, and sync replicas with no server.

- **Fit:** good
- **Status:** published (0.7.4 on 2026-11-28)
- **Link:** https://crates.io/crates/spacedb-sdk
- **Stands in for:** `rusqlite`, `sqlx`, `diesel`, `sea-orm`, `postgres`, `tokio-postgres`, `mongodb`, `redis`, `sled`, `automerge`, `yrs`
- **The established alternative:** If you need SQL queries, joins and an existing operations team, Postgres or SQLite are the established answer and SpaceDB is not a drop-in for them. Automerge and Yjs (`yrs`) are established CRDT libraries; SpaceDB builds on `yrs` and adds per-field consistency tiers, capabilities and metering.
- **Before you rely on it:** Its default `rusty-alloc` feature installs rusty_alloc as the global allocator: an app that declares its own must set `default-features = false`, and so must any library. It depends on blake3, whose build script compiles C and assembly unless you turn on blake3's `pure` feature (`newinternet check` tells you how). Mesh replication (the `managed-db` service) is in Preview; local replicas and export/import sync work today.

The model in one line: open, schema, grant, write and read with an honest outcome, strong only when you mean it. Every write returns what it actually achieved (`Local`, `Committed`, `Stale`, `Unavailable`), and a `Strong` field refuses under a network split instead of diverging.

The layers, each published on its own: `spacedb-store` (encrypted key-value), `spacedb-crdt` (convergent documents), `spacedb-replica` (anti-entropy sync over a `Transport` seam), `spacedb-durability` (erasure-coded shards and self-repair), `spacedb-access` (signed capabilities), `spacedb-query` and `spacedb-vector` (compute and private RAG next to the data), `spacedb-consistency` (the tiers), `spacedb-meter` (budgets). Lesson: `newinternet learn show sync-01`.

## Systems: memory, compression, formats

### `deputy-cli` (partial fit)

Deputy: own your dependencies. Download every crate into a local encrypted vault, verify hashes, scan changes and gate what reaches production.

- **Fit:** partial
- **Status:** published (0.4.3 on 2026-11-28)
- **Link:** https://crates.io/crates/deputy-cli
- **The established alternative:** `cargo vet`, `cargo deny` and `cargo audit` are established supply-chain tools and work well alongside it.
- **Before you rely on it:** `cargo install deputy` installs a stranger's AI assistant; ours is `cargo install deputy-cli`.

### `rusty_alloc-api` (good fit)

rusty_alloc as your program's allocator: a pure-Rust remake of mimalloc v2.4.5; a double free aborts instead of corrupting memory.

- **Fit:** good
- **Status:** published (2.6.0 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_alloc-api
- **Stands in for:** `mimalloc`, `libmimalloc-sys`, `tikv-jemallocator`, `jemallocator`, `jemalloc-sys`, `snmalloc-rs`, `dlmalloc`
- **Measured:** Total instructions retired on real programs at parity with mimalloc (lua 0.96x, perl 0.99x, sqlite 0.995x) and below jemalloc (lua 0.83x, perl 0.89x, sqlite 0.98x). *Method:* Instruction counts on real programs. *Source:* README of rusty_alloc-api 2.6.0 on crates.io, read 2026-11-28
- **The established alternative:** mimalloc and jemalloc (C) are the established fast allocators; the published evidence here is parity, not a speed win.
- **Before you rely on it:** Declare it once, in the binary, never in a library. Releases below 0.4.0 are unsound; `newinternet check` enforces the floor.

`rusty_alloc` is the core; `rusty_alloc-api` is the safe surface you add. `rusty_alloc_default` is a ready-made seam crate that installs it for you. The `secure` feature adds guard pages and encrypted free lists (about 4-7% more instructions, per the project).

### `rusty_alloc_default` (good fit)

A one-line seam that installs rusty_alloc as the global allocator; the default feature of the UI chrome crates.

- **Fit:** good
- **Status:** published (0.1.6 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_alloc_default
- **Before you rely on it:** Linking it installs an allocator: if your binary declares its own, turn off the `rusty-alloc` default feature of whatever pulls this in.

### `rusty_csv` (good fit)

CSV reader with borrowed fields and limits for untrusted files, plus encoding detection, delimiter sniffing and quoting.

- **Fit:** good
- **Status:** published (0.1.0 on 2026-12-19)
- **Link:** https://crates.io/crates/rusty_csv
- **Stands in for:** `csv`
- **Measured:** 1.33-2.05x faster than the csv crate on borrowed fields and 1.08-1.46x on owned records. *Method:* Five files read by both, against csv 1.4.0, with a run of each crate against itself between 0.99x and 1.02x. *Source:* README of rusty_csv 0.1.0, read 2026-12-19
- **The established alternative:** `csv` is the established reader, with serde support and header handling that rusty_csv leaves to you.
- **Before you rely on it:** No headers and no type inference. It keeps an unterminated quote as data where pandas raises an error. Pass your own `Limits` for anything a user uploads. gzip and Zstandard input are optional features.

### `rusty_expressions` (good fit)

Regular expressions with Oniguruma's syntax (look-around, backreferences, named groups) in pure Rust; no_std + alloc, wasm32.

- **Fit:** good
- **Status:** published (0.2.5 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_expressions
- **Stands in for:** `onig`, `onig_sys`, `fancy-regex`, `pcre2`, `pcre2-sys`
- **Measured:** About 3x faster than libonig on search, winning 23 of 23 benchmark cases (ours/onig = 0.32 overall); compile about 2x faster. *Method:* The README's benchmark against libonig. *Source:* README of rusty_expressions 0.2.5 on crates.io, read 2026-11-28
- **The established alternative:** The `regex` crate is the established, guaranteed-linear-time engine; use it unless you need look-around or backreferences. `fancy-regex` adds those on top of `regex`.

### `rusty_json_turbo` (good fit)

serde_json, forked and made faster: the same API, the same output bytes, the same errors, gated byte-identical against upstream on every commit.

- **Fit:** good
- **Status:** published (0.3.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_json_turbo
- **Stands in for:** `serde_json`, `simd-json`, `sonic-rs`
- **Measured:** 1.21-1.23x on string-heavy stringify, 1.21x on key-heavy struct parse, 1.26x on typed streams over a reader, 1.89x on RawValue over a reader; parity to about 1.05x elsewhere. *Method:* Each net of the ~19% instantiation bias of comparing two builds of the same crate. *Source:* README of rusty_json_turbo 0.3.3 on crates.io, read 2026-11-28
- **The established alternative:** `serde_json` itself is the established crate; `simd-json` and `sonic-rs` are faster parsers with different APIs.
- **Before you rely on it:** Install it as a `[patch.crates-io]` table pointing at the fork's git release tag, never as a renamed dependency; then run `cargo update -p serde_json` and check `cargo tree -i serde_json` names the fork. `newinternet check` verifies all of this.

### `rusty_time-api` (partial fit)

Trustworthy time: the typed ops of rusty_time, a pure-Rust NTPv4 + NTS client and server (chrony remade).

- **Fit:** partial
- **Status:** published (0.3.2 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_time-api
- **Stands in for:** `sntpc`, `rsntp`
- **The established alternative:** chrony (C) is the established NTP daemon.
- **Before you rely on it:** `cargo add rusty_time` installs a stranger's timer crate; ours is `rusty_time-api` plus the `rusty_time-daemon` (rtimed) and `rusty_time-ctl` (rtimec) crates. `rusty_time-wasm` keeps NTP time in a browser.

### `rusty_wires` (not yet)

WireGuard in pure Rust: a tunnel for Linux, and an engine you can embed, with post-quantum keys between two of its own.

- **Fit:** not-yet
- **Status:** published (0.2.0 on 2026-12-19)
- **Link:** https://crates.io/crates/rusty_wires
- **Measured:** One TCP stream level with the kernel's WireGuard (313-328 against 317-321 Mbit/s); four streams sent 21% slower. *Method:* Two dual-core Arm Cortex-A53 routers over their own 5 GHz link, four runs of 30 s each, before post-quantum keys were added. *Source:* README of rusty_wires, read 2026-12-19
- **The established alternative:** The Linux kernel's WireGuard is the reviewed, established choice. `boringtun` is an established Rust implementation.
- **Before you rely on it:** Experimental: its own README says not to protect anything with it yet, and nobody outside has reviewed it. To embed a tunnel use `rusty_wires_engine`; the protocol alone is `rusty_wires_proto`. `wg-quick` uses the kernel's WireGuard wherever that is loaded, so check `rusty-wires status`.

### `rusty_xml` (good fit)

XML in pure Rust (libxml2 remade): parse, tree, SAX, reader, writer, XPath and validation.

- **Fit:** good
- **Status:** published (0.10.6 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_xml
- **Stands in for:** `libxml`, `libxml2-sys`, `xml-rs`, `quick-xml`, `roxmltree`, `sxd-document`, `sxd-xpath`
- **Measured:** 1.6-2.2x faster than libxml2 on every file in every pair; 62 of 64 comparisons byte-identical against pinned xmllint. *Method:* Paired runs with a C-vs-C null arm per row. *Source:* README of rusty_xml 0.10.6 on crates.io, read 2026-11-28
- **The established alternative:** `quick-xml` and `roxmltree` are established, lighter pure-Rust parsers; reach for rusty_xml when you need what libxml2 does (XPath, validation, SAX).

### `rusty_zlib` (good fit)

Deflate, zlib and gzip: the house fork of zlib-rs, output byte-identical to zlib-ng; flate2 users switch with one [patch] line.

- **Fit:** good
- **Status:** published (0.1.3 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_zlib
- **Stands in for:** `libz-sys`, `libz-ng-sys`, `miniz_oxide`, `zlib-rs`
- **The established alternative:** `zlib-rs` upstream and `miniz_oxide` (flate2's default) are the established pure-Rust choices.
- **Before you rely on it:** Under flate2, patch the `zlib-rs` package to the fork's git tag in your workspace root; a patch to the package name `rusty_zlib` is silently ignored. Verify with `cargo tree -i zlib-rs`.

### `rusty_zstd` (good fit)

Zstandard compression (RFC 8878), levels -7 to 22, dictionaries, seekable frames, multi-threading, with no dependencies.

- **Fit:** good
- **Status:** published (0.5.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_zstd
- **Stands in for:** `zstd`, `zstd-sys`, `zstd-safe`, `ruzstd`, `lz4-sys`
- **Measured:** Codec-only encode at 0.89-1.30x C zstd's speed at level 1 and 0.75-0.94x at level 3; decode at 0.42-0.86x of C's on large inputs (slower); output 1.76% larger than C at level 3 on the full corpus. *Method:* In-process, no checksum or I/O, against `zstd -b -T1` on six silesia files; sizes over the full 355 MB corpus (measured for 0.4.0). *Source:* README of rusty_zstd 0.5.1 on crates.io, read 2026-11-28
- **The established alternative:** The `zstd` crate binds facebook's C library and is faster, especially at decode. `ruzstd` is an established pure-Rust decoder.
- **Before you rely on it:** Compress before you encrypt, and keep attacker-influenced data in a different frame from secrets.

## User interface

### `rusty_a11y` (good fit)

Accessibility helpers as HTML string builders: labelled glyphs, ARIA live regions, status announcements; no DOM crate, no JavaScript.

- **Fit:** good
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_a11y
- **Before you rely on it:** Default feature `rusty-alloc` installs rusty_alloc; set `default-features = false` if your app declares its own allocator, and always in a library.

### `rusty_symbols` (good fit)

Unicode glyph constants for Rust UIs, ASCII-safe in source and pinned to text presentation.

- **Fit:** good
- **Status:** published (0.1.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_symbols
- **Before you rely on it:** Default feature `rusty-alloc` installs rusty_alloc; set `default-features = false` if your app declares its own allocator, and always in a library.

### `rusty_tokens` (good fit)

Design tokens for Rust UIs: semantic CSS custom properties with neutral defaults and a `:root` sheet emitter.

- **Fit:** good
- **Status:** published (0.2.1 on 2026-11-28)
- **Link:** https://crates.io/crates/rusty_tokens
- **Before you rely on it:** Default feature `rusty-alloc` installs rusty_alloc; set `default-features = false` if your app declares its own allocator, and always in a library.

### `thoth` (good fit)

The three UI chrome crates (symbols, tokens, a11y) in one, plus Oniguruma remade. Used by git tag.

- **Fit:** good
- **Status:** git
- **Link:** https://github.com/Remade-With-Rust/thoth
- **Before you rely on it:** `thoth` on crates.io is an unrelated bibliographic API. Depend on it by git at the newest release tag: `thoth = { git = "https://github.com/Remade-With-Rust/thoth", tag = "vX.Y.Z" }`.

