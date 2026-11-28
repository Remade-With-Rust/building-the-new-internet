+++
id = "sync-03"
track = "sync"
track_title = "Data that syncs without a server (SpaceDB)"
order = 3
title = "Sync across the mesh"
minutes = 30
status = "coming-soon"
+++

## Coming soon

The `managed-db` service, which keeps SpaceDB replicas on the MATA mesh for you, is in
**Preview**: the building blocks exist (sync over SpaceDB's `Transport` seam, erasure-coded
storage, metering), but it is not open for self-serve use yet.

When it opens, this lesson will connect the notebook from sync-01 and sync-02 to the mesh. The
`Notebook` code will not change: the same `Database`, schema and operations run on top, and the
network fills in the transport underneath.

Until then, the export and import you wrote in sync-02 is a complete, working sync: you can carry
the bytes between devices any way you like.
