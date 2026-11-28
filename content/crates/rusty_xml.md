+++
name = "rusty_xml"
title = "XML in pure Rust (libxml2 remade): parse, tree, SAX, reader, writer, XPath and validation."
category = "Systems: memory, compression, formats"
fit = "good"
status = "published"
repository = "https://github.com/Remade-With-Rust/rusty_xml"
version_checked = "0.10.6"
checked = "2026-11-28"
replaces = ["libxml", "libxml2-sys", "xml-rs", "quick-xml", "roxmltree", "sxd-document", "sxd-xpath"]
alternative = "`quick-xml` and `roxmltree` are established, lighter pure-Rust parsers; reach for rusty_xml when you need what libxml2 does (XPath, validation, SAX)."

[[measured]]
claim = "1.6-2.2x faster than libxml2 on every file in every pair; 62 of 64 comparisons byte-identical against pinned xmllint."
method = "Paired runs with a C-vs-C null arm per row."
source = "README of rusty_xml 0.10.6 on crates.io, read 2026-11-28"
+++
