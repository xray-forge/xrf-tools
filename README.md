<img src="https://xray-forge.github.io/xrf-book/images/xrf-tools-banner%400.5x.png" alt="XRF Tools">

# XRF Tools

[![nightly build](https://github.com/xray-forge/xrf-tools/actions/workflows/build_and_test.yml/badge.svg?branch=main)](https://github.com/xray-forge/xrf-tools/actions/workflows/build_and_test.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg?style=flat)](./LICENSE)
[![language-rust](https://img.shields.io/badge/language-Rust-orange.svg?style=flat)](https://www.rust-lang.org/)

XRF Tools is a set of open-source programs for S.T.A.L.K.E.R. games on the X-Ray 1.6 engine.

| Program                                                  | Purpose                                                               | Platforms      |
| -------------------------------------------------------- | --------------------------------------------------------------------- | -------------- |
| [CLI](https://xray-forge.github.io/xrf-tools/cli/)       | Check, convert, pack and build game files from a terminal or a script | Windows, Linux |
| [Editor](https://xray-forge.github.io/xrf-tools/editor/) | Browse and edit game files in a desktop application                   | Windows        |
| [Game](https://xray-forge.github.io/xrf-tools/game/)     | A new engine with its own game data, in development                   | Windows        |

## Install

Download the programs from the [nightly release](https://github.com/xray-forge/xrf-tools/releases/tag/nightly). Each one
is a separate archive, and there is no installer. The
[installation guide](https://xray-forge.github.io/xrf-tools/start/installation) explains which archive to choose and how
to update it.

## Programs

### CLI

`xrf-cli` is for repeated work, scripts and CI. Its commands cover:

- archives and whole `gamedata` directories;
- LTX configs, dialogs, translations and script exports;
- models, animations, textures, icons, sounds and particle effects;
- levels and spawn files;
- crash reports of the game.

Commands can write their results as JSON for other programs to read.

### Editor

<img src=".github/assets/xrf-editor-levels.webp" alt="XRF Editor: the list of tools, then flights over five levels in the level viewer">

XRF Editor has a separate tool for each kind of work:

- browse, unpack and pack archives, or pack changes as a patch;
- browse, format and check LTX configs;
- browse the script functions that TypeScript code declares;
- preview models in 3D and arrange their animations into sequences;
- browse textures, edit their descriptors and create bump maps;
- edit and pack the sheet of inventory icons;
- view, decompile and compile levels;
- browse, edit, unpack, pack and build spawn files;
- edit, import, build, format and check translations;
- check, decompile and compile a whole `gamedata` directory.

### Game

`xrf-game` is a new engine for games in the world of S.T.A.L.K.E.R. It is an early prototype. The game data that it
needs is not published yet, and the files of the original games do not work with it as they are.

## Compatibility

The CLI and the editor support the original Call of Pripyat first. Other games and mods on X-Ray 1.6 can use different
file formats, and support for them is being added.

Commands and editor tools can overwrite the files they work on. Keep a copy of the originals.

## Build from source

The repository is a Rust workspace. The editor is a Tauri application with a React interface.

### Prerequisites

1. Install [Git LFS](https://git-lfs.com/) before you clone the repository. In an existing clone, run `git lfs pull`.
   The build fails without the files stored there.
2. Install Rust with [rustup](https://rustup.rs/). To build the editor, also install:
   - Node.js 26 or later;
   - the pnpm version named in the root `package.json`;
   - [Tauri's system prerequisites](https://v2.tauri.app/start/prerequisites/).
3. From the root of the repository, install the pinned Rust toolchain and
   [Cargo Make](https://github.com/sagiegurari/cargo-make), which runs every task:

   ```powershell
   rustup toolchain install
   cargo install cargo-make --locked
   ```

Linux, macOS and the packaging tasks need a few more packages. The
[development guide](./DEVELOPMENT.md#prerequisites) lists them.

### Build

Build the CLI, the editor or both:

```powershell
cargo make build-cli-release
cargo make build-editor-release
```

The programs are written to `target/release`. The editor's task first installs its TypeScript dependencies and downloads
the native libraries it needs.

## Contribute

Run the editor in watch mode while you work on it:

```powershell
cargo make dev-editor
```

Run the complete check suite before you propose a change:

```powershell
cargo make verify
```

The [development guide](./DEVELOPMENT.md) describes every task, the build profiles and the native libraries. End-to-end
tests of the three programs are in the [xrf-tools-e2e repository](https://github.com/xray-forge/xrf-tools-e2e).

## Documentation and support

- [Documentation](https://xray-forge.github.io/xrf-tools/): installation, guides and reference.
- [CLI reference](https://xray-forge.github.io/xrf-tools/cli/): every command and option.
- [Issue tracker](https://github.com/xray-forge/xrf-tools/issues): report a problem or suggest an improvement.

XRF Tools is released under the [MIT License](./LICENSE).
