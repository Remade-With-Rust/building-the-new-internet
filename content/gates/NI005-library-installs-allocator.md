+++
id = "library-installs-allocator"
code = "NI005"
title = "Libraries leave the allocator to the app"
severity = "error"
kind = "mechanical"
playbook = ["G4"]
fix = "Add `default-features = false` to that dependency in the library's Cargo.toml."

[data]
# the installer list is shared with allocator-in-binary

[[data.installers]]
crate = "spacedb-sdk"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_symbols"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_tokens"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_a11y"
feature = "rusty-alloc"

[[data.installers]]
crate = "rusty_alloc_default"
+++

Some crates install rusty_alloc through a default feature, which is right for an app and wrong for a library: Cargo features add up across the whole build, so a library that keeps the default makes the choice for every app downstream, and an app that already has an allocator then fails to link. The check looks at library-only packages.
