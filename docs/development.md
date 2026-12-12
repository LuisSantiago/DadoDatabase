# Development notes

- The internal application identifier and OS keyring service name remain unchanged to preserve saved profiles and credentials.
- Each query opens a new connection. Persistent transactions, explicit cancellation, multiple separate result sets, a visual DDL editor, user/role management and file import are not yet implemented. A timeout does not guarantee remote writes were cancelled.
- Free-form query results are limited to 1,000 rows. Table pages contain 100 rows; browsing without a primary key has no guaranteed stable order. Complex values may be represented by type/debug text; binary previews are limited to 128 bytes.
- Catalogs support up to 20,000 column and 20,000 foreign-key rows. Incomplete catalogs disable grid editing and related-record navigation. Grid edits require a complete supported primary key, cannot edit primary-key fields, and are not available for arbitrary SQL results. SQLite does not support UPDATE SET DEFAULT.
- TLS certificate verification is enabled by default. With SQLx through SSH, host verification can fail because the connection uses a loopback endpoint. Never disable verification on an untrusted network. Verify server fingerprints independently before adding known_hosts entries.
- Client read-only controls are not a replacement for server permissions. PostgreSQL and MySQL/MariaDB request read-only transactions; SQLite opens the file read-only. SQL Server relies on database-account privileges.
- Passwords are optionally saved in the OS credential store (Linux requires a working Secret Service). Workspace and SQL history are stored locally in SQLite. Avoid putting secrets in SQL or exporting sensitive rows.
- Test against disposable instances of each engine and SSH before production use. Automated tests cover SQLite, URI parsing, query building, composite keys, and locale fallback. Screenshot fixtures are not integration tests.
