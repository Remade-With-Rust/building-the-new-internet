+++
id = "no-c-toolchain"
code = "NI001"
title = "No C toolchain in the build"
severity = "error"
kind = "mechanical"
playbook = ["G2"]
fix = "Swap the crate for a pure-Rust one (`newinternet swap` suggests one), turn on the feature named above, or state the exception with a reason under [workspace.metadata.newinternet] allow-c."

[data]
build_tools = ["cc", "cmake", "bindgen", "pkg-config", "vcpkg", "autotools", "cxx-build", "nasm-rs"]
pure_sys = ["windows-sys", "linux-raw-sys", "js-sys", "web-sys", "core-foundation-sys"]


[data.conditional]
# crate = the feature that turns its C build off
blake3 = "pure"

[data.known_upstream]
# crate = the house crates it is known to arrive through
ring = ["mid-verify", "mid-issuer", "kms-client", "mid-signin"]

[data.c_crates]
ring = "C and assembly crypto; prefer RustCrypto crates"
aws-lc-rs = "C crypto (AWS-LC); prefer RustCrypto, or state the reason"
openssl = "binds OpenSSL; use rustls with a RustCrypto provider"
native-tls = "uses OpenSSL on Linux; use rustls"
zstd = "binds facebook's C zstd; use rusty_zstd"
rusqlite = "compiles SQLite; use spacedb-sdk"
onig = "binds the Oniguruma C library; use rusty_expressions"
mimalloc = "C allocator; use rusty_alloc-api"
tikv-jemallocator = "C allocator; use rusty_alloc-api"
jemallocator = "C allocator; use rusty_alloc-api"
snmalloc-rs = "C++ allocator; use rusty_alloc-api"
ffmpeg-next = "binds the FFmpeg C libraries; see remade-ffmpeg"
opus = "binds libopus; use rusty-opus"
libxml = "binds libxml2; use rusty_xml"
lcms2 = "binds Little CMS; see rusty_icc"
turbojpeg = "binds libjpeg-turbo; use rusty_jpeg"
mozjpeg = "binds mozjpeg; use rusty_jpeg"
llama-cpp-2 = "binds llama.cpp (C++); the playbook keeps C/C++ inference stacks out"
ort = "binds ONNX Runtime (C++); the playbook keeps ONNX Runtime out"
tch = "binds libtorch (C++); the playbook keeps torch out"
whisper-rs = "binds whisper.cpp (C++); see ffai-mercury"
prost-build = "runs the system protoc; use a pure-Rust protobuf code generator"
ssh2 = "binds libssh2; see the russh fork"
+++

A mesh node has no C compiler, and `wasm32` has none at all. A dependency that compiles C (a `-sys` crate, or a build script using `cc`, `cmake` or `bindgen`) breaks cross-compiling, browser builds and the memory-safety story at once.

The check walks every package your build can reach through normal and build dependencies, for every target, and names the chain that pulls each C crate in. Bindings that compile nothing (`windows-sys`, `js-sys`, `web-sys`, `linux-raw-sys`) are allowed. When a C crate arrives only through a house crate that has a known upstream issue, the check reports a warning instead of a failure, because your manifest cannot fix it.
