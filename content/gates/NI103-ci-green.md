+++
id = "ci-green"
code = "NI103"
title = "CI is green on the default branch"
severity = "error"
kind = "manual"
playbook = ["G8"]
fix = "Fix the failing job, or run `newinternet check` in CI with the GitHub Action (see the README)."
command = "gh run list -L 1"
+++

A gate that runs only on your machine is a gate that stops running. The GitHub Action in this repository runs `newinternet check` on every push.
