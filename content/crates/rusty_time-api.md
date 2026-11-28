+++
name = "rusty_time-api"
title = "Trustworthy time: the typed ops of rusty_time, a pure-Rust NTPv4 + NTS client and server (chrony remade)."
category = "Systems: memory, compression, formats"
fit = "partial"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_time"
version_checked = "0.3.2"
checked = "2026-11-28"
replaces = ["sntpc", "rsntp"]
alternative = "chrony (C) is the established NTP daemon."
caveat = "`cargo add rusty_time` installs a stranger's timer crate; ours is `rusty_time-api` plus the `rusty_time-daemon` (rtimed) and `rusty_time-ctl` (rtimec) crates. `rusty_time-wasm` keeps NTP time in a browser."
+++
