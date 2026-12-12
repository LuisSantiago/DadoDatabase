# Releasing DadoDatabase

The source and distribution repository is now public: `LuisSantiago/DadoDatabase`. GitHub Actions uses its built-in `GITHUB_TOKEN` with `contents: write` for the manual release workflow. A separate repository or personal access token is no longer needed.

## Signed releases

1. Generate a persistent keypair locally: `npm run tauri -- signer generate -w ~/.tauri/dadodatabase.key`. Keep the private key backed up and never commit it.
2. Configure Actions secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (if applicable). Configure the Actions variable `DADODATABASE_UPDATER_PUBLIC_KEY` with the literal contents of the public key.
3. Bump the same version in package.json, Cargo.toml and tauri.conf.json.
4. Run **Publish signed DadoDatabase draft** on main. The workflow enables signed updater artifacts and targets this repository.
5. Verify all four matrix builds and the draft assets, including `latest.json` and the signatures, then publish the release. Do not publish a partial draft.

Normal CI builds do not enable the signed updater channel. Install the first signed release manually. AppImage supports in-app updates; Linux DEB packages should be updated manually or through a package repository. Tauri update signing is not Windows/macOS code signing or notarization. The application asks before installing an update and restores SQL editor tabs after restart, not table results.

See [Tauri's official guide](https://v2.tauri.app/distribute/pipelines/github/) and [updater documentation](https://v2.tauri.app/plugin/updater/).

Windows builds now produce MSI only, using the lightweight WebView2 download bootstrapper. Internet access is needed during installation only if the WebView2 runtime is missing. The normal CI pipeline installs the MSI and checks that the desktop frontend reports startup. On Windows, diagnostic logs are at `%LOCALAPPDATA%\DadoDatabase\startup.log`. They contain startup stages, not SQL or credentials.

## Portable and browser previews

The regular Windows build includes a portable ZIP alongside the MSI. These preview artifacts are unsigned. The browser demo is deployed by `pages.yml`; enable Settings → Pages → Source → GitHub Actions. For SignPath onboarding and signing workflow configuration, see [code signing policy](code-signing.md). Do not apply a Tauri update signature before Authenticode signing changes the installer bytes; regenerate the update signatures and manifest after the final signed installer is produced.

The normal main-branch CI publishes a single explicitly unsigned prerelease per version after all build jobs pass. It never replaces existing assets. No Tauri update manifest is generated for previews. The portable ZIP has an independent startup smoke test on Windows.
