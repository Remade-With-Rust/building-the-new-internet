+++
id = "service-shape"
code = "NI106"
title = "A service is ready to run on someone else's machine"
severity = "error"
kind = "manual"
playbook = ["G11"]
fix = "Work through the deploy page's readiness list: mID sign-in, SpaceDB with an off-box copy, a health route, config from environment and secrets only, and refusing to start without its keys."
+++

A service that generates a fresh key when its real one is missing orphans every piece of data encrypted with the old one. Refuse with a sentence instead. Start it with an empty environment and check that it refuses clearly.
