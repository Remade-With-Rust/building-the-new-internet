+++
id = "per-entry-storage"
code = "NI108"
title = "Every stored item has its own key"
severity = "error"
kind = "manual"
playbook = ["architecture"]
fix = "Store each item (note, contact, setting) under its own key such as `notes:{id}`; never serialize a whole collection into one value."
+++

Two devices editing different items offline must both keep their edits when they sync. If the whole collection is one value, every offline edit conflicts with every other and one side's work is lost.
