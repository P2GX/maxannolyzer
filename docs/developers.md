# Developers

MaxoDx Curator is a [Tauri](https://v2.tauri.app/) app with a Rust backend (`src-tauri/`) and an
Angular front end (`src/`). Ontologies are read with
[ontolius](https://docs.rs/ontolius/latest/ontolius/).

## Run and build

You need [Node.js](https://nodejs.org) 22 and [Rust](https://rustup.rs). On Linux, also install
the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/P2GX/maxodx-curator.git
cd maxodx-curator
npm ci
npm run tauri dev
```

To create installers, see [Build a release locally](#build-a-release-locally).

The Rust tests need a built front end:

```bash
npm run build && cargo test --manifest-path src-tauri/Cargo.toml
```

The NPM packages `@tauri-apps/*` and the matching Rust crates must have the same major and minor
version.

## Build a release locally

This needs no GitHub Actions. It builds installers for the system you are on only.

```bash
npm ci
npm run tauri build
```

The files are in `src-tauri/target/release/bundle/`:

| System | Installer |
|---|---|
| macOS | `dmg/MaxoDxCurator_<version>_<processor>.dmg` (the app itself is in `macos/`) |
| Windows | `nsis/MaxoDxCurator_<version>_x64-setup.exe`, `msi/*.msi` |
| Linux | `deb/*.deb`, `rpm/*.rpm`, `appimage/*.AppImage` |

On an Apple Silicon Mac, this builds for Intel Macs. The files are then in
`src-tauri/target/x86_64-apple-darwin/release/bundle/`:

```bash
rustup target add x86_64-apple-darwin
npm run tauri build -- --target x86_64-apple-darwin
```

To publish local builds, open **Releases** on GitHub, choose **Draft a new release**, pick the
version tag, attach the files and publish.

## Release with GitHub Actions

Commit your work first. Then this command raises the version in `package.json`, `Cargo.toml`,
`Cargo.lock` and `tauri.conf.json`, commits and creates a tag:

```bash
npm version patch
```

Push the commit and the tag:

```bash
git push --follow-tags
```

GitHub Actions builds the installers and attaches them to a **draft** release. Check them, then
publish the release on GitHub.

### Notarizing the macOS installer

The workflow signs the macOS app only ad hoc. To spare users the warning, build the `.dmg` on a
Mac with your Developer ID (`APPLE_SIGNING_IDENTITY` and the `APPLE_API_*` variables, see the
[Tauri signing guide](https://v2.tauri.app/distribute/sign/macos/)), notarize it, and replace the
file in the draft release:

```bash
npm run tauri build
xcrun notarytool submit <file>.dmg --key <key>.p8 --key-id <id> --issuer <issuer> --wait
xcrun stapler staple <file>.dmg
```

## Documentation

These pages are built with [MkDocs Material](https://squidfunk.github.io/mkdocs-material/) and
published by GitHub Actions on every push to `master`. To preview them:

```bash
pip install mkdocs-material
mkdocs serve
```
