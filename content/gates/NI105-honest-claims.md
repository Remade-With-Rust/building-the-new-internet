+++
id = "honest-claims"
code = "NI105"
title = "Every claim in the README is measured"
severity = "error"
kind = "manual"
playbook = ["G10"]
fix = "Remove any speed or size claim you cannot back with a measurement and its method; copy service statuses from the playbook's deploy page, never upgrade them."
+++

A number needs a method: what was compared, on what data, how many runs, and how noisy the measurement was. The playbook's performance page has the bar.
