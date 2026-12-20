# DadoDatabase native preview 0.12.0

This is an experimental Rust/Slint desktop build. The default pipeline builds Windows x64, Linux x64, macOS aarch64 and macOS x86_64. The legacy application remains available separately with its existing version and downloads.

Native connection manager, SQL editor, table data editor, column structure, sorting, filters, SQL files, history, favorites, transaction controls and CSV/JSON export. Advanced graphical schema design, diagrams, multiple result tabs and full localization are not yet at feature parity.

## Database navigator

The left panel is a single expandable tree. Click a saved connection to connect and discover its databases; expand a database or schema to see its tables and views. Table labels are only the object names: full identifiers are retained separately for SQL and are never split on dots. A click selects the object and prepares a preview query; double-click or press Enter to open the table data browser (100 rows per server page). Ctrl+F / Command+F searches loaded connections and objects and temporarily reveals matching branches.

MySQL/MariaDB show the non-system databases accessible to the login, loading other databases on demand. SQL Server and Athena discover their visible databases and load metadata when expanded, subject to server/catalog permissions. PostgreSQL uses the database configured in the connection and groups tables by schema; create another connection profile for another PostgreSQL database. SQLite displays its file name and objects from the main database. Metadata is bounded to 2,000 databases and 10,000 objects per loaded database, with a partial-list indicator if truncated. Search does not query unopened databases.

The refresh button reloads the selected database or connection, and the explicit connection controls remain separate from expanding/collapsing the cached tree. Transaction protections and existing connection credentials are unchanged.

## Table data editor

- Open a table in the navigator with a double-click. The data-first view can expand or collapse the SQL editor; **Structure** shows names, types, key/nullable/generated/default flags.
- Editing requires a writable connection, a transactional base table, a supported primary key, and supported value types. SQLite, PostgreSQL, MySQL/MariaDB (InnoDB), and SQL Server have engine-specific paths. Athena, views, tables without supported primary keys and ad hoc query results remain read-only.
- Double-click a cell, type a value, then press Enter or Apply. Use the explicit NULL and DEFAULT controls (DEFAULT only for inserts). Empty text is not NULL. Existing primary keys and generated/identity cells are protected.
- Add a row, duplicate the selected row (keys and generated columns are left at DEFAULT), or mark an existing row for deletion. Click Delete again to restore a marked row. Changes remain local until Save, with a visible pending count. New rows with required columns must be completed.
- Save (Ctrl+S / Cmd+S) asks for confirmation, then runs the entire batch in a separate transaction. The writer rechecks metadata, uses original primary keys and compares original changed values (all representable original values for deletion); each mutation must report exactly one affected row. A conflict or ordinary database error rolls back the batch. If a rollback or commit cannot be verified, the grid disables retry; inspect the server before discarding and reopening. Database triggers and external effects are governed by the server, not the client.
- Pending edits block connection changes, paging, filtering, queries, exports and close. Manual transactions must be completed before opening a table editor. Save or discard before continuing.
- Click a column header to cycle ascending/descending/default ordering. Select a cell and filter its column: text matches substrings, supported non-text types match parsed exact values, NULL uses IS NULL. Server paging uses primary-key ordering where available; pages without keys are best-effort while the underlying data changes. Only the displayed server page is exported. Copy cell/row copies the displayed value(s).
- Open/save UTF-8 .sql files, execute with Ctrl+Enter, and keep query history/favorites scoped to the current connection. The native SQL editor still lacks multiple query/result tabs, syntax highlighting and autocomplete. SQL Server and platform-specific packaging require their respective integration/runtime checks.

## Existing data

Close the legacy application and export a backup before evaluating the preview. At first startup the native app reads `dabase.sqlite` and copies its workspace into `workspace-native.json` inside the same application data directory. It does not replace the original database. Changes made in the native workspace do not automatically synchronize back to the legacy application. DadoDatabase continues to use the existing OS credential vault service for stored passwords. Do not edit the same live database from both applications at once without understanding the transaction implications.

## Common welcome, updates and support

Ctrl+F (Command+F on macOS) focuses the application search. The welcome screen shares donation and update buttons, the same core principles and a product-specific tip.

The identical files `native/ui/theme.slint`, `native/ui/suite.slint` and `native/src/suite_native.rs` are maintained together across DadoPass, DadoNotes and DadoDatabase. Theme tokens select green, blue or coral without changing layout and control behavior.

The native client retrieves `https://dadoapi.in.com.es//api/records/v1/application_releases?limit=20`. Its complete lookup has a five-second deadline, bounded pagination and a platform-specific SemVer comparison. Only published records for the correct application ID and compatible native assets from the corresponding official GitHub release repository are accepted. For native releases use filenames containing `_native_` and the existing per-platform URL fields (Windows ZIP, Linux DEB, macOS DMG). The Store manages MSIX updates. The download button opens the verified repository URL in the system browser; the app does not download and execute installers automatically or send workspace information.

Build:
```sh
cargo test --locked --manifest-path native/Cargo.toml
cargo run --locked --manifest-path native/Cargo.toml
```

The Windows MSIX uses configurable Partner Center variables; without identity values it is only a test package and is not Store-ready. Existing public releases are not replaced by preview artifacts.

## Native screenshots (fictional data)

[Light](screenshots/native-light.png) · [Dark](screenshots/native-dark.png) · [Welcome](screenshots/native-welcome.png) · [Tree search](screenshots/native-search.png) · [Data view](screenshots/native-data.png) · [Inline editing](screenshots/native-editing.png)
