+++
id = "compress-then-encrypt"
code = "NI110"
title = "Compress before encrypting, secrets in their own frame"
severity = "error"
kind = "manual"
playbook = ["stack"]
fix = "Compress first, then encrypt; never compress attacker-influenced data in the same frame as a secret."
+++

Encrypted data does not compress, so compressing afterwards does nothing. Compressing a secret together with data an attacker can influence leaks the secret through the compressed size.
