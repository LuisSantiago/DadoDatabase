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

## Native desktop development preview (0.12.0)

The default desktop workflow now builds a native Rust/Slint application for Windows x64, Linux x64 and macOS Intel/Apple Silicon without WebView. This is a test preview, not a feature-complete replacement. Native connection tree, SQL editor, transactional inline table editing with pending changes, inserts, duplicates and deletes, server-side pagination, sorting and filters, column structure, SQL files, connection-scoped history and favorites, transaction controls and CSV/JSON export. Editing requires a writable transactional table with supported data types and a primary key; views and arbitrary SQL query results remain read-only. Advanced graphical schema design, diagrams, multiple result tabs and full localization are not yet at feature parity.

[Native build artifacts](https://github.com/LuisSantiago/DadoDatabase/actions/workflows/build.yml) · [Native migration and update notes](docs/native.md). The existing legacy downloads are unchanged.

## Try it online

<p><a href="https://luissantiago.github.io/DadoDatabase/"><img alt="Try online demo" src="https://img.shields.io/badge/Try%20online%20demo-SQLite-E84823?style=for-the-badge"></a></p>

The browser demo runs a disposable SQLite sample shop locally, with fictional data, SQL editing, schema browsing, ER diagrams and settings. External connections and desktop updates are disabled. Reload to reset the sample. The demo link becomes available once GitHub Pages deployment succeeds.

[![Made with Slint](docs/slint-attribution.png)](https://slint.dev/)

## Download

**Current preview: v0.10.5.** Choose your platform to download the installer directly.

<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_x64_en-US.msi"><img alt="Download Windows x64 MSI" src="https://img.shields.io/badge/Windows-MSI%20x64-E84823?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_x64_portable.zip"><img alt="Download Windows x64 portable ZIP" src="https://img.shields.io/badge/Windows-Portable%20ZIP-4E4E4D?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_aarch64.dmg"><img alt="Download macOS Apple Silicon DMG" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20DMG-E84823?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_x64.dmg"><img alt="Download macOS Intel DMG" src="https://img.shields.io/badge/macOS-Intel%20DMG-4E4E4D?style=for-the-badge&logo=apple&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_amd64.AppImage"><img alt="Download Linux x64 AppImage" src="https://img.shields.io/badge/Linux-AppImage%20x64-E84823?style=for-the-badge&logo=linux&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/DadoDatabase_0.10.5_amd64.deb"><img alt="Download Linux x64 DEB" src="https://img.shields.io/badge/Linux-DEB%20x64-4E4E4D?style=for-the-badge&logo=linux&logoColor=white"></a>
</p>

[Verify SHA-256 checksums](https://github.com/LuisSantiago/DadoDatabase/releases/download/v0.10.5-preview/SHA256SUMS.txt) · [Other versions and release notes](https://github.com/LuisSantiago/DadoDatabase/releases)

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

[Changelog](CHANGELOG.md)


### Windows Microsoft Store package

The Windows GitHub Actions build creates a separate unsigned MSIX artifact. See [Microsoft Store packaging and signing](docs/windows-store.md) for identity configuration, testing and submission.
