+++
id = "real-topology-tests"
code = "NI111"
title = "Tests exercise the real deployment shape"
severity = "error"
kind = "manual"
playbook = ["workflow"]
fix = "Add a test that uses two independent connections or processes, the way production does, not one shared in-memory object."
+++

A test that shares one in-memory object between two "clients" can pass while two real processes cannot share anything at all. Ask of every passing test: does this run the way it will be deployed?
