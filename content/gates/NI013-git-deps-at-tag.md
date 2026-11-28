+++
id = "git-deps-at-tag"
code = "NI013"
title = "Git dependencies point at a release tag"
severity = "error"
kind = "mechanical"
playbook = ["stack"]
fix = "Add `tag = \"vX.Y.Z\"` (the newest release tag: `gh api repos/<owner>/<repo>/tags --jq '.[0].name'`) and remove `branch`."
+++

A branch moves under you; a bare commit says nothing about what it is. A tag is a named release a reviewer can read, and the lockfile still records the exact commit it resolved to. A `rev` pin is reported as a warning: acceptable only with a stated reason, for a repository that has no release tag yet.
