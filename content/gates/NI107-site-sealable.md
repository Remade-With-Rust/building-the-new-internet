+++
id = "site-sealable"
code = "NI107"
title = "A static site is ready to seal"
severity = "error"
kind = "manual"
playbook = ["G12"]
fix = "Build the site into one folder of static files, compress assets with rusty_zstd, and keep it free of any server it depends on."
+++

Hosting on the mesh (Preview) takes a folder of content-addressed files. The deploy command that seals it is not publicly released yet, so this is a checklist item for now.
