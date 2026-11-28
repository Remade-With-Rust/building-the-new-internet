+++
id = "no-database-client"
code = "NI009"
title = "No database client and no connection string"
severity = "error"
kind = "mechanical"
playbook = ["deploy"]
fix = "Keep data in SpaceDB (`cargo add spacedb-sdk`, then `newinternet learn show sync-01`) and remove the client crate and the connection string."

[data]
schemes = ["postgres", "postgresql", "mysql", "mariadb", "mongodb", "mongodb+srv", "redis", "rediss", "sqlserver", "mssql", "cockroachdb", "jdbc:postgresql"]
env_keys = ["DATABASE_URL"]


[data.crates]
postgres = "a Postgres client"
tokio-postgres = "a Postgres client"
deadpool-postgres = "a Postgres connection pool"
sqlx = "a SQL client"
diesel = "a SQL ORM"
sea-orm = "a SQL ORM"
rusqlite = "SQLite, compiled from C"
libsqlite3-sys = "SQLite, compiled from C"
mysql = "a MySQL client"
mysql_async = "a MySQL client"
mongodb = "a MongoDB client"
redis = "a Redis client"
tiberius = "a SQL Server client"
scylla = "a ScyllaDB/Cassandra client"
+++

On the New Internet there is no data centre to connect to: data lives encrypted on the devices and nodes near its owner. A Postgres URL or a SQL client crate means the app depends on a server that the mesh does not have, and that its users do not control. The check looks for database client crates in your manifests and for connection strings (`postgres://`, `mongodb://`, `DATABASE_URL` and so on) in your code and configuration.
