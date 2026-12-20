# Changelog

## [0.12.0] Native development preview

- Editable table browser with staged cell updates, new and duplicated rows, deletion/restore, NULL and DEFAULT controls, and pending-cell highlighting.
- Atomic batch save with primary-key predicates, original-value conflict detection, schema revalidation and exactly-one affected-row checks. Unverified outcomes disable retries.
- Server-side pages, column sorting and typed filters, structure inspection, copy cell/row, SQL file opening and saving, and connection-scoped history/favorites.
- Data-first collapsible editor, dark/light themes, keyboard shortcuts and improved compact layout.
- SQLite edit, rollback, schema, pagination and filter tests; MariaDB and PostgreSQL disposable integration fixtures on Linux CI.

## [0.11.2] Native development preview

- Unified expandable connection/database/schema tree; table and view names are displayed without database or schema prefixes.
- Lazy metadata loading for databases, with combined search and connection-status indicators.
- Select a table to prepare a qualified SQL preview; double-click or press Enter to load up to 100 rows.
- The navigator distinguishes identically named tables in different databases or schemas, including identifiers with literal dots.
- Added real MariaDB/PostgreSQL navigator fixtures to the Linux native CI job.

## [0.11.1] Native development preview

- Consistent welcome and support screen with donation, update check and product-specific tip.
- Ctrl+F / Cmd+F focuses search; rounded scroll rails and improved navigation.

## [0.11.0] Native development preview

- Unified native Dado visual language, welcome, update catalogue and support.
- Native connection manager, SQL editor, paged grid, history, favorites, transaction controls, CSV/JSON export, and the original Rust database drivers and SSH/Athena code. Advanced graphical schema design, diagrams, inline cell editing, multiple result tabs and full localization are not yet at feature parity.
- Windows x64 ZIP and configurable unsigned MSIX, Linux x64 DEB and tar.gz, macOS Intel and Apple Silicon DMG.
- No embedded browser in the native build; legacy workflow remains separate.

## [0.10.6] - 2026-12-19

- Unify the About window and voluntary bug, suggestion and contact forms; align each request with the TrailBase record schema.
- Build unsigned Windows MSIX packages with configurable Partner Center identity alongside existing installers.
- Release closed SQL editor models and unused table metadata.
- Correct the update-service URL and delegate updates to Microsoft Store for packaged installations.


## [0.10.5] - 2026-12-19

### Changed

- Keep the white Dado Suite welcome panel and coral accent, with the same layout and controls as DadoNotes and DadoPass.
- Limit the visible startup check to two seconds while keeping manual checks separate.
- Move this release history out of the README.

### Fixed

- Dismissing an update check prevents its result from reopening the dialog.

## [0.10.4] - Update dialog fix

- The **Check for updates** dialog can be dismissed independently of the Help window.
- See the [v0.10.4 preview release](https://github.com/LuisSantiago/DadoDatabase/releases/tag/v0.10.4-preview) for the published installers.

## [0.10.1] - Lazy explorer and scoped table metadata

- Default page size 15, with one extra row to detect the next page. No automatic count by default.
- Connection loads names only; table lists load on opening Tables; MySQL/MariaDB use SHOW FULL TABLES for the selected database only.
- Table-scoped columns and foreign keys, cached independently; explicit explorer refresh invalidates caches. Full catalog queries remain for deliberate schema designer and diagram actions.
- Avoid repetitive status renders and table-browse history writes.

## [0.10.0] - Catalog navigation and pagination

- Load schemas on connection; database/schema and table groups start collapsed. Expand to fetch tables.
- Server-side table pagination and conservative single-table SELECT pagination with manual count, first/previous/next/last and configurable size (50 by default).
- Complex SELECTs and scripts run unchanged and use local pagination over loaded results. Counts and page queries can incur server costs; stable ordering needs a unique ORDER BY. PostgreSQL and SQL Server list schemas in the configured database; cross-database sessions are not introduced.

## [0.9.5] - Multiplatform distribution

- Restore Windows, Linux x64 and macOS Intel/Apple Silicon build and release targets.
- Verify all six installer/portable assets before publishing; exclude Linux packaging helper binaries.
- Restore live MariaDB and PostgreSQL integration checks on Linux.

## [0.9.4] - Pinned workspace and close safeguards

- Preserve pinned table tabs on refresh and restore their descriptors on restart; connect/load only when selected.
- Native save dialog for schema migration exports as well as result files, configuration and basic dumps.
- Explicit warning when an operation is running, and do not close while it remains active.
- Keep only one Windows build per branch running for subsequent pushes.

## [0.9.3] - Workspace organization and native exports

- Pin and bulk-close tabs from their context menus, with protection for pinned tabs and staged changes.
- Persistent collapsible connection folders, move connections and folder actions.
- Native save dialogs for SQL, CSV, JSON, basic database/table exports, transaction history and configuration.
- Configuration export excludes stored credentials, SQL history, favorites and query results; connection metadata remains sensitive.
- Warn before closing connected sessions or losing pending work; never automatically commit transactions.

## [0.9.2] - Inline insertion and table operations

- New rows are editable immediately, including empty tables and tables without a primary key; writes are staged until Save.
- Table creation, rename, copy, empty, drop, import and export are grouped in one toolbar; destructive DDL remains reviewed.
- Temporarily build Windows x64 only; macOS and Linux matrix entries are retained as comments.

## [0.9.1] - Workspace refinement

- Unified native type picker; PostgreSQL arrays and additional built-in types, MySQL/MariaDB ENUM and SET definitions.
- Native SQLite file chooser, explicit connection buttons, resizable navigator, connected tab styling and column markers.
- Inline inserts/duplicates, basic inline structure edits and a cell inspector, command palette, density and export actions.
- Reduced nested vertical scrolling and expanded English/Spanish UI labels.

## [0.9.0] - Desktop workspace

- Connection-colored tabs and hierarchical database navigator with expandable table columns and foreign keys.
- Inline row editing with staged changes, save/discard and duplicate-row form.
- SQL statement/script execution, independent result tabs, execution log, SQL file open/save and editor context menu.
- Expanded native type selection, grid-based table creation and interactive draggable ER diagrams.
- Configurable local transaction history with retention and optional SQL storage.
- In-app feedback forms targeting the Dado TrailBase record API; server contract still requires verification.

## [0.8.1] - Scoped imports and explorer polish

- Import runs in a separate session, targeting the selected MySQL/MariaDB database, PostgreSQL schema or Athena database.
- Corrected database selection for new tables, context menu dismissal and base-table dump filtering.

## [0.8.0] - Database explorer

- Main-window schema explorer with databases, schemas, tables and contextual operations.
- MariaDB/MySQL catalog across accessible schemas, fallback column inspection and partial metadata reporting.
- Amazon Athena connection via AWS CLI v2 and AWS profiles (requires local CLI).
- Connection colors and confirmation-only production mode; no typed connection name.
- Basic SQL dump and SQL/CSV import, context menus and browser menu suppression.

## [0.7.0] - Transaction workspace

- Production connection mode requires explicit managed transactions for protected writes; advanced SQL and DDL are blocked in protected mode.
- Native BEGIN, COMMIT and ROLLBACK, pending write count, in-memory session history and uncertain-outcome handling.
- Managed transactions are excluded from idle disconnect; reconnect and profile edits require resolving the transaction.
- New coral and graphite die/database brand, polished workspace and isolated settings scrolling with reduced-motion support.

## [0.6.0] - Schema designer

- Visual DDL operations for five database engines, with per-engine capabilities, ordered composite indexes and relationships, SQL preview, change queue, export, typed confirmation and catalog refresh.
- Connection-level permission for the visual designer; SQL server privileges remain the security boundary.
- Advanced SQL for engine-specific objects and reviewed migrations. No automatic destructive SQLite rebuild.
- Schema designer available in the local browser demo.

## [0.5.0]

- Browser demo with a local, disposable SQLite database and no external connections.
- Portable Windows ZIP in CI; documented Authenticode signing process and MIT license.

- Lightweight Windows MSI-only distribution with WebView2 downloaded only when needed and an installed-app startup smoke test.
- Persistent database sessions, configurable idle disconnect, status and manual reconnect.
- Settings for language, theme, startup updates, connection and query timeouts, SQL editor and history.
- Optional white startup welcome panel with the local Dado Estudio logo, privacy commitments, rotating tips in all 12 languages and a bounded update check. Disable the panel or restore it in Settings / Help.
- Startup diagnostics in `%LOCALAPPDATA%\DadoDatabase\startup.log`.

## [0.4.0]

- English-first README and interface; ten additional UI locales with English fallback.
- New database-cylinder logo with red glasses, consistent with Dado Estudio branding.
- Release, build, download, stars and issue badges, download links and sponsor button.
- Interface previews and reproducible screenshot workflow using fictional data.
- Public GitHub feedback and same-repository release configuration.

## [0.3.0]

- Rebranded Dabase as DadoDatabase; corporate orange and gray palette.
- Spanish and English UI, keyboard shortcuts and help dialog.
- Signed updater integration and startup checking when configured.
- Foreign-key navigation with visible, automatic SQL filters.
- Sponsor and feedback buttons.

## [0.2.0]

- Connection URL import, including common unescaped credential characters.
- Table data grid, context menus, editing, inserts, deletes, server-side filters and pagination.
- Schema inspection, primary and foreign keys, indexes, ER diagrams and related-record navigation.

## [0.1.0]

- Initial Rust / Tauri proof of concept for five SQL engines.
- SSH tunnels, saved connections, local credential storage, Monaco editor, favorites, history and exports.
