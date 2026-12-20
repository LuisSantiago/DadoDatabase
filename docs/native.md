# DadoDatabase native preview 0.11.1

This is an experimental Rust/Slint desktop build. The default pipeline builds Windows x64, Linux x64, macOS aarch64 and macOS x86_64. The legacy application remains available separately with its existing version and downloads.

Native connection manager, SQL editor, paged grid, history, favorites, transaction controls, CSV/JSON export, and the original Rust database drivers and SSH/Athena code. Advanced graphical schema design, diagrams, inline cell editing, multiple result tabs and full localization are not yet at feature parity.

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

[Light](screenshots/native-light.png) · [Dark](screenshots/native-dark.png) · [Welcome](screenshots/native-welcome.png)
