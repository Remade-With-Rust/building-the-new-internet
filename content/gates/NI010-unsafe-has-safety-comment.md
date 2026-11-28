+++
id = "unsafe-has-safety-comment"
code = "NI010"
title = "Every unsafe block says why it is sound"
severity = "error"
kind = "mechanical"
playbook = ["unsafe"]
fix = "Put a `// SAFETY:` comment directly above each unsafe block or impl, stating the invariant that makes it sound; if you cannot state one, remove the unsafe."
+++

`unsafe` tells the compiler "trust me": it stops checking, and you promise the code is still correct. The promise has to be written down where the next reader will see it, so every `unsafe { }` block and `unsafe impl` needs a `// SAFETY:` comment just above it (or on the same line). The check ignores comments and strings, so the word `unsafe` in prose does not count.
