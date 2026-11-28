+++
id = "ops-before-buttons"
code = "NI109"
title = "Every feature is an op before it is a button"
severity = "error"
kind = "manual"
playbook = ["architecture"]
fix = "Move the behaviour out of the UI event handler into a function (an op) that a test, the CLI and an AI agent can call."
+++

If a feature only exists inside a button's click handler, nothing else can use it: not a test, not a script, not an agent. Build the op, then the button that calls it.
