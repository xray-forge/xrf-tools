<img src="https://xray-forge.github.io/xrf-book/images/xrf-tools-banner%400.5x.png" alt="XRF Tools">

# XRF Tools

[![nightly build](https://github.com/xray-forge/xrf-tools/actions/workflows/build_and_test.yml/badge.svg?branch=main)](https://github.com/xray-forge/xrf-tools/actions/workflows/build_and_test.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg?style=flat)](./LICENSE)
[![language-rust](https://img.shields.io/badge/language-Rust-orange.svg?style=flat)](https://www.rust-lang.org/)

XRF Tools is an open-source editor and command-line toolkit for reading, validating, editing, packing, and converting
assets for S.T.A.L.K.E.R.: Call of Pripyat–style X-Ray games.

## Get XRF Tools

[Download the nightly builds](https://github.com/xray-forge/xrf-tools/releases/tag/nightly).

- **Windows:** XRF Editor and CLI.
- **Linux:** CLI.

## What it includes

### XRF Editor

XRF Editor, the Windows desktop application, provides focused workspaces for:

- browsing, extracting, and packing X-Ray archive volumes;
- browsing LTX configs, dialog trees, quests, info portions, character profiles, and script exports, and formatting or
  validating LTX files;
- previewing OGF visuals and their motions in 3D;
- inspecting, unpacking and packing spawn files and icon sprite sheets;
- parsing, editing, building, and checking translations;
- validating assembled `gamedata` trees.

<img src=".github/assets/xrf-editor-levels.webp" alt="XRF Editor: the list of tools, then flights over five levels in the level viewer">

### Command-line interface

`xrf-cli` is for repeatable local work, scripts, and CI. Its command groups cover X-Ray archives, assembled game data,
LTX configurations, dialogs and script externs, DDS and THM textures, OGF models, OMF motions, particle libraries, spawn
files, icon sprites, and translations. Commands can emit JSON reports for automation.

The [CLI reference](https://xray-forge.github.io/xrf-book/tools/cli/cli.html) documents every command and option.

## Compatibility

XRF Tools targets vanilla Call of Pripyat assets first. Support is expanding to other X-Ray 1.6–based forks, whose
format and engine differences can vary by project. Validate write operations against a copy of the assets you intend to
ship.

## Build from source

The repository is a Rust workspace with a Tauri editor and React UI.

### Install prerequisites

Install [Git LFS](https://git-lfs.com/) before cloning, or run `git lfs pull` after: the build refuses a checkout
without its files.

- **CLI:** the Rust toolchain pinned in `rust-toolchain.toml` and
  [Cargo Make](https://github.com/sagiegurari/cargo-make).
- **Editor:** also Node.js 26 or later, the pnpm version named in the root `package.json`, and
  [Tauri's system prerequisites](https://v2.tauri.app/start/prerequisites/). The Tauri CLI comes locked with
  `packages/xrf-editor-ui`.
- **`package-*` tasks:** also Node.js and [cargo-about](https://github.com/EmbarkStudios/cargo-about).

`.github/actions/cargo-tools` pins the Cargo Make and cargo-about versions that CI installs. See
[Development commands](./DEVELOPMENT.md#prerequisites) for the remaining system packages and native libraries.

After installing Rust, Node.js, and pnpm, install the project tools, then the locked TypeScript workspace at the root:

```powershell
rustup toolchain install
cargo install cargo-make --locked
cargo install cargo-about --locked
pnpm install --frozen-lockfile
```

### Build and run

```powershell
cargo make build-cli-release
cargo make build-editor-release
```

For editor development, run its backend and UI together:

```powershell
cargo make dev-editor
```

See [Development commands](./DEVELOPMENT.md) for the complete task reference.

Run the complete local check suite before contributing a change:

```powershell
cargo make verify
```

CLI e2e tests live in the [xrf-tools-e2e repository](https://github.com/xray-forge/xrf-tools-e2e).

## Documentation and support

- [XRF Book](https://xray-forge.github.io/xrf-book/tools/tools.html) — guides for the application and CLI.
- [CLI reference](https://xray-forge.github.io/xrf-book/tools/cli/cli.html) — generated command and option reference.
- [Issue tracker](https://github.com/xray-forge/xrf-tools/issues) — report a reproducible problem or propose an
  improvement.
- [MIT License](./LICENSE)
