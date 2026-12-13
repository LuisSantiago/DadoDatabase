# Schema designer

Open Schema designer from the connection sidebar, a table's structure toolbar or the ER diagram. The designer uses the actual catalog, not example names. New connections are read-only by default and visual DDL is opt-in. The native command rejects schemaChange requests on read-only or non-opt-in profiles. This is a UI guard, not a SQL sandbox: restrict DDL privileges using the database account. Manual SQL remains a power-user feature.

## Operations

Create tables with typed columns, defaults, composite primary keys and supported identity syntax. Rename/drop/copy tables, clear rows, add/rename/drop columns; modify types, nullability and defaults where supported. Create/drop indexes (including ordered composite and unique indexes), primary/unique/check constraints and named foreign keys with update/delete actions. Create/drop views, schemas, databases and sequences where supported. Advanced SQL accepts one reviewed statement for triggers, routines, roles, grants, comments and other engine-specific definitions; it is not a full object-specific GUI. The target database must support the statement and permissions.

The designer does not add CASCADE automatically. SQLite does not visually rebuild existing tables; use an explicitly reviewed migration that preserves constraints, indexes, triggers and data. SQLite uses DELETE rather than TRUNCATE. MySQL/MariaDB MODIFY replaces a complete column definition and can drop attributes not represented in the form: review carefully or use Advanced SQL. SQL Server defaults use named constraints. Modern database versions are required for rename/drop-column syntax. Views, specialized types, partitioning and engine-specific constraints may require manual SQL. Copy is explicitly structure-only for PostgreSQL/MySQL/MariaDB, data-only for SQLite/SQL Server; not a full backup. Creating/dropping databases requires an appropriate admin connection.

## Applying a plan

Add operations to the review queue. Reorder or remove steps, inspect generated SQL, export a .sql file or open it in the regular SQL editor. Apply requires a writable opt-in connection, a complete catalog, the exact connection name and acknowledgement of backup/risk. Steps execute sequentially, without automatic replay or blanket transaction. A failure stops the plan; prior steps may have committed and timeouts may leave uncertain results. Refresh the catalog and verify database state before retrying. Data tabs and schema caches are invalidated after applying. Do not put credentials in exported plans. Use an isolated test database before production.

The browser demo uses a disposable SQLite database with schema editing enabled. It cannot reach external databases. Reload to reset.

The create-table form also supports multiple named foreign keys, including SQLite. Advanced SQL offers engine-specific starting templates for views, triggers, routines, users/roles, privileges, sequences and supported rename operations. Replace template object names and definitions before execution; the templates are not a full visual manager. Existing SQLite tables still require a manually reviewed rebuild for unsupported alterations. SQL Server catalog display retains common length and precision attributes. MySQL/MariaDB replacement definitions require a separate acknowledgement; primary-key column modifications use Advanced SQL.

## 0.8.0 workspace

The designer now lives in the main window. The explorer lists visible databases (MySQL/MariaDB), schemas in the connected database (PostgreSQL/SQL Server), SQLite main, or Athena catalog databases. Partial metadata is shown rather than discarded. Right-click a database, table or column for operations. The old visual DDL opt-in and typed-name confirmation are no longer required; read-only and managed transaction constraints still apply. Production prompts before applying changes. Athena uses advanced SQL templates, not relational ALTER/index/transaction features.
