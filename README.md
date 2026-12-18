<p align="center">
  <img src="app-icon.svg" width="120" alt="DadoDatabase logo: a database inside a three-dimensional die">
</p>

<h1 align="center">DadoDatabase</h1>
<p align="center"><strong>Your databases. Without the fuss.</strong><br>
A lightweight, cross-platform SQL client built with Rust and Tauri.</p>

<p align="center">
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/LuisSantiago/DadoDatabase?include_prereleases&style=flat-square&color=E84823"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/LuisSantiago/DadoDatabase/actions/workflows/build.yml/badge.svg"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases"><img alt="Total downloads" src="https://img.shields.io/github/downloads/LuisSantiago/DadoDatabase/total?style=flat-square&color=4E4E4D"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/LuisSantiago/DadoDatabase?style=flat-square"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/issues"><img alt="Open issues" src="https://img.shields.io/github/issues/LuisSantiago/DadoDatabase?style=flat-square"></a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/LuisSantiago"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-Sponsor-E84823?style=for-the-badge&logo=githubsponsors&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/issues/new/choose"><img alt="Bugs and suggestions" src="https://img.shields.io/badge/Bugs%20%26%20suggestions-GitHub-4E4E4D?style=for-the-badge&logo=github"></a>
</p>

## Try it online

<p><a href="https://luissantiago.github.io/DadoDatabase/"><img alt="Try online demo" src="https://img.shields.io/badge/Try%20online%20demo-SQLite-E84823?style=for-the-badge"></a></p>

The browser demo runs a disposable SQLite sample shop locally, with fictional data, SQL editing, schema browsing, ER diagrams and settings. External connections and desktop updates are disabled. Reload to reset the sample. The demo link becomes available once GitHub Pages deployment succeeds.

## Download

**Current preview: v0.10.4.** Choose your platform to download the installer directly.

<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_x64_en-US.msi"><img alt="Download Windows x64 MSI" src="https://img.shields.io/badge/Windows-MSI%20x64-E84823?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_x64_portable.zip"><img alt="Download Windows x64 portable ZIP" src="https://img.shields.io/badge/Windows-Portable%20ZIP-4E4E4D?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_aarch64.dmg"><img alt="Download macOS Apple Silicon DMG" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20DMG-E84823?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_x64.dmg"><img alt="Download macOS Intel DMG" src="https://img.shields.io/badge/macOS-Intel%20DMG-4E4E4D?style=for-the-badge&logo=apple&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_amd64.AppImage"><img alt="Download Linux x64 AppImage" src="https://img.shields.io/badge/Linux-AppImage%20x64-E84823?style=for-the-badge&logo=linux&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/DadoDatabase_0.10.4_amd64.deb"><img alt="Download Linux x64 DEB" src="https://img.shields.io/badge/Linux-DEB%20x64-4E4E4D?style=for-the-badge&logo=linux&logoColor=white"></a>
</p>

[Verify SHA-256 checksums](https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.4-preview/SHA256SUMS.txt) · [Other versions and release notes](https://github.com/LuisSantiago/DadoDatabase/releases)

This is an unsigned preview. Smart App Control can block unsigned Windows binaries; keep security protections enabled and use the browser demo or an isolated VM if needed.

## A database client that stays out of your way

Connect to PostgreSQL, MySQL, MariaDB, SQLite or SQL Server. Browse tables, run queries, edit data, and follow foreign keys without switching tools. DadoDatabase runs locally; no hosted backend, account or telemetry is required.

## Screenshots and interface

The following are screenshots of the actual React interface in a browser using fictional data and a mocked desktop bridge. The [screenshots workflow](https://github.com/LuisSantiago/DadoDatabase/actions/workflows/screenshots.yml) captures the actual React interface in a browser with a mocked desktop bridge and a sample database; it does not connect to a real server.

<!-- screenshots:start -->
<p align="center"><img src="docs/screenshots/workspace.png" width="900" alt="SQL workspace and table grid screenshot"></p>
<p align="center"><img src="docs/screenshots/connection.png" width="440" alt="Connection dialog screenshot"> <img src="docs/screenshots/relationships.png" width="440" alt="Entity relationship diagram screenshot"></p>
<p align="center"><img src="docs/screenshots/schema-designer.png" width="900" alt="Schema designer screenshot"></p>
<p align="center"><img src="docs/screenshots/transactions.png" width="720" alt="Transactions workspace screenshot"></p>
<!-- screenshots:end -->

## Features

| Connections | SQL workspace | Data and schema |
| --- | --- | --- |
| PostgreSQL, MySQL, MariaDB | Monaco SQL editor | Server-side pagination and filters |
| SQLite and SQL Server | Query tabs, favorites and history | Edit, insert and delete rows |
| Paste a connection URL | CSV and JSON export | NULL, current date, default values |
| SSH tunnels and TLS verification | Keyboard shortcuts | Primary and foreign keys, indexes |
| OS credential store | Light and dark themes | Related records and ER diagrams |

- Navigate to a foreign-key target in a new tab with the selected value already applied as a SQL filter.
- **12 interface languages:** English (default), Spanish, Portuguese, French, German, Simplified Chinese, Hindi, Arabic, Russian, Japanese, Indonesian and Bengali. New locales cover core controls; missing strings fall back to English. Database errors retain their original wording.
- Signed update support for configured release builds; check on startup or manually, with consent before installation.

## Keyboard shortcuts

| Windows / Linux | macOS | Action |
| --- | --- | --- |
| Ctrl + Enter or F9 | Cmd + Enter or F9 | Run SQL |
| Ctrl + N | Cmd + N | New connection |
| Ctrl + T | Cmd + T | New query tab |
| Ctrl + W | Cmd + W | Close tab |
| Ctrl + S | Cmd + S | Save favorite query |
| Ctrl + Shift + F | Cmd + Shift + F | Find tables |
| F5 | F5 | Refresh data |
| F1 | F1 | Help and shortcuts |
| Esc | Esc | Dismiss menus |

## Getting started

1. Create a connection or paste a connection URL, for example `postgresql://demo:password@localhost:5432/sample` (fictional credentials).
2. Review TLS and SSH settings, then test and save. SQLite uses an existing local file.
3. Open a table or run a query. Use right-click to edit values, filter results or navigate relationships.

Use **Transactions** to start a managed transaction, inspect pending statements, commit or roll back. Mark critical connections **Production database** to require explicit transactions and block advanced SQL/DDL. See [transaction safety and limitations](docs/transactions.md).

Open **Schema designer** from a connection, table structure or ER diagram. Enable **Allow schema designer changes** on a writable connection to apply reviewed DDL; otherwise the designer only generates SQL. See [supported schema operations and limitations](docs/schema-designer.md).

Use a restricted database account for read-only access. Review SQL writes before confirming them. Never include connection URLs, passwords or confidential query results in public reports.

## Build from source

Install Node.js 22, stable Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Linux also needs `libdbus-1-dev` and `pkg-config`; Windows requires C++ build tools and Perl for vendored OpenSSL.

```bash
npm install
npm run tauri -- icon app-icon.svg
npm run tauri -- dev
```

Build installers with `npm run tauri -- build`. Run the TypeScript checks with `npm run build`, tests with `node --experimental-strip-types --test tests/schema.test.mts tests/i18n.test.mts tests/preferences.test.mts tests/ddl.test.mts`, and Rust tests with `cargo test --manifest-path src-tauri/Cargo.toml`.

For release signing and current technical limits, see [Release guide](docs/releasing.md) and [Development notes](docs/development.md).

## Dado Suite

[DadoPass](https://github.com/LuisSantiago/DadoPass) · [DadoNotes](https://github.com/LuisSantiago/DadoNotes)

DadoPass 0.4.x source previews add **Copy for DadoDatabase** to Database entries. Copy a connection URL from an unlocked DadoPass vault and paste it into DadoDatabase's existing **Import connection URL** field. This is an explicit, local clipboard workflow, not an unattended password-sharing API. Review the server, database and TLS settings before connecting. The clipboard may contain credentials temporarily.

## Feedback and support

[Report a bug](https://github.com/LuisSantiago/DadoDatabase/issues/new?template=bug_report.md) · [Request a feature](https://github.com/LuisSantiago/DadoDatabase/issues/new?template=feature_request.md) · [Buy me a coffee](https://github.com/sponsors/LuisSantiago)

The source code is available under the [MIT license](LICENSE). Third-party dependencies retain their respective licenses.

## Code signing policy

Windows previews are currently unsigned. We are preparing an application to SignPath Foundation; no signing service or trusted publisher is claimed until acceptance and verification. See [code signing policy](docs/code-signing.md), [privacy policy](docs/privacy.md), and [license](LICENSE). Keep Windows security protections enabled.

## Changelog

### 0.10.4 — Update dialog fix

- The **Check for updates** dialog can be dismissed independently of the Help window.
- See the [v0.10.4 preview release](https://github.com/LuisSantiago/DadoDatabase/releases/tag/v0.10.4-preview) for the published installers.

### 0.10.1 — Lazy explorer and scoped table metadata

- Default page size 15, with one extra row to detect the next page. No automatic count by default.
- Connection loads names only; table lists load on opening Tables; MySQL/MariaDB use SHOW FULL TABLES for the selected database only.
- Table-scoped columns and foreign keys, cached independently; explicit explorer refresh invalidates caches. Full catalog queries remain for deliberate schema designer and diagram actions.
- Avoid repetitive status renders and table-browse history writes.

### 0.10.0 — Catalog navigation and pagination

- Load schemas on connection; database/schema and table groups start collapsed. Expand to fetch tables.
- Server-side table pagination and conservative single-table SELECT pagination with manual count, first/previous/next/last and configurable size (50 by default).
- Complex SELECTs and scripts run unchanged and use local pagination over loaded results. Counts and page queries can incur server costs; stable ordering needs a unique ORDER BY. PostgreSQL and SQL Server list schemas in the configured database; cross-database sessions are not introduced.

### 0.9.5 — Multiplatform distribution

- Restore Windows, Linux x64 and macOS Intel/Apple Silicon build and release targets.
- Verify all six installer/portable assets before publishing; exclude Linux packaging helper binaries.
- Restore live MariaDB and PostgreSQL integration checks on Linux.

### 0.9.4 — Pinned workspace and close safeguards

- Preserve pinned table tabs on refresh and restore their descriptors on restart; connect/load only when selected.
- Native save dialog for schema migration exports as well as result files, configuration and basic dumps.
- Explicit warning when an operation is running, and do not close while it remains active.
- Keep only one Windows build per branch running for subsequent pushes.

### 0.9.3 — Workspace organization and native exports

- Pin and bulk-close tabs from their context menus, with protection for pinned tabs and staged changes.
- Persistent collapsible connection folders, move connections and folder actions.
- Native save dialogs for SQL, CSV, JSON, basic database/table exports, transaction history and configuration.
- Configuration export excludes stored credentials, SQL history, favorites and query results; connection metadata remains sensitive.
- Warn before closing connected sessions or losing pending work; never automatically commit transactions.

### 0.9.2 — Inline insertion and table operations

- New rows are editable immediately, including empty tables and tables without a primary key; writes are staged until Save.
- Table creation, rename, copy, empty, drop, import and export are grouped in one toolbar; destructive DDL remains reviewed.
- Temporarily build Windows x64 only; macOS and Linux matrix entries are retained as comments.

### 0.9.1 — Workspace refinement

- Unified native type picker; PostgreSQL arrays and additional built-in types, MySQL/MariaDB ENUM and SET definitions.
- Native SQLite file chooser, explicit connection buttons, resizable navigator, connected tab styling and column markers.
- Inline inserts/duplicates, basic inline structure edits and a cell inspector, command palette, density and export actions.
- Reduced nested vertical scrolling and expanded English/Spanish UI labels.

### 0.9.0 — Desktop workspace

- Connection-colored tabs and hierarchical database navigator with expandable table columns and foreign keys.
- Inline row editing with staged changes, save/discard and duplicate-row form.
- SQL statement/script execution, independent result tabs, execution log, SQL file open/save and editor context menu.
- Expanded native type selection, grid-based table creation and interactive draggable ER diagrams.
- Configurable local transaction history with retention and optional SQL storage.
- In-app feedback forms targeting the Dado TrailBase record API; server contract still requires verification.

### 0.8.1 — Scoped imports and explorer polish

- Import runs in a separate session, targeting the selected MySQL/MariaDB database, PostgreSQL schema or Athena database.
- Corrected database selection for new tables, context menu dismissal and base-table dump filtering.

### 0.8.0 — Database explorer

- Main-window schema explorer with databases, schemas, tables and contextual operations.
- MariaDB/MySQL catalog across accessible schemas, fallback column inspection and partial metadata reporting.
- Amazon Athena connection via AWS CLI v2 and AWS profiles (requires local CLI).
- Connection colors and confirmation-only production mode; no typed connection name.
- Basic SQL dump and SQL/CSV import, context menus and browser menu suppression.

### 0.7.0 — Transaction workspace

- Production connection mode requires explicit managed transactions for protected writes; advanced SQL and DDL are blocked in protected mode.
- Native BEGIN, COMMIT and ROLLBACK, pending write count, in-memory session history and uncertain-outcome handling.
- Managed transactions are excluded from idle disconnect; reconnect and profile edits require resolving the transaction.
- New coral and graphite die/database brand, polished workspace and isolated settings scrolling with reduced-motion support.

### 0.6.0 — Schema designer

- Visual DDL operations for five database engines, with per-engine capabilities, ordered composite indexes and relationships, SQL preview, change queue, export, typed confirmation and catalog refresh.
- Connection-level permission for the visual designer; SQL server privileges remain the security boundary.
- Advanced SQL for engine-specific objects and reviewed migrations. No automatic destructive SQLite rebuild.
- Schema designer available in the local browser demo.

### 0.5.0

- Browser demo with a local, disposable SQLite database and no external connections.
- Portable Windows ZIP in CI; documented Authenticode signing process and MIT license.

- Lightweight Windows MSI-only distribution with WebView2 downloaded only when needed and an installed-app startup smoke test.
- Persistent database sessions, configurable idle disconnect, status and manual reconnect.
- Settings for language, theme, startup updates, connection and query timeouts, SQL editor and history.
- Optional white startup welcome panel with the local Dado Estudio logo, privacy commitments, rotating tips in all 12 languages and a bounded update check. Disable the panel or restore it in Settings / Help.
- Startup diagnostics in `%LOCALAPPDATA%\DadoDatabase\startup.log`.

### 0.4.0

- English-first README and interface; ten additional UI locales with English fallback.
- New database-cylinder logo with red glasses, consistent with Dado Estudio branding.
- Release, build, download, stars and issue badges, download links and sponsor button.
- Interface previews and reproducible screenshot workflow using fictional data.
- Public GitHub feedback and same-repository release configuration.

### 0.3.0

- Rebranded Dabase as DadoDatabase; corporate orange and gray palette.
- Spanish and English UI, keyboard shortcuts and help dialog.
- Signed updater integration and startup checking when configured.
- Foreign-key navigation with visible, automatic SQL filters.
- Sponsor and feedback buttons.

### 0.2.0

- Connection URL import, including common unescaped credential characters.
- Table data grid, context menus, editing, inserts, deletes, server-side filters and pagination.
- Schema inspection, primary and foreign keys, indexes, ER diagrams and related-record navigation.

### 0.1.0

- Initial Rust / Tauri proof of concept for five SQL engines.
- SSH tunnels, saved connections, local credential storage, Monaco editor, favorites, history and exports.
