# Development commands

Run every task with `cargo make <task>` from the repository root. The root `Makefile.toml` defines all tasks, and each
task runs once for the whole workspace. List them with `cargo make --list-all-steps`.

CI's Windows jobs run the same tasks, so a passing `cargo make verify` means their checks pass too. The desktop tasks
use the Tauri CLI version locked in `packages/xrf-editor-ui`, so the only tools to install globally are `cargo-make`
and, for the `package-*` tasks, `cargo-about`, at the versions `.github/actions/cargo-tools` pins for CI.

[ENVIRONMENT.md](./ENVIRONMENT.md) lists every environment variable the binaries and the build read.
`crates/xrf-env-flags` generates it. To add a variable, add it to that crate's table instead of reading it with
`std::env`.

## Common workflows

| Goal                                   | Command                           |
| -------------------------------------- | --------------------------------- |
| Develop the editor                     | `cargo make dev-editor`           |
| Develop the editor with optimized Rust | `cargo make dev-editor-optimized` |
| Build the CLI for local use            | `cargo make build-cli`            |
| Build the editor for local use         | `cargo make build-editor`         |
| Run the complete pre-push check suite  | `cargo make verify`               |

`dev-editor` starts the Tauri backend and the Vite UI in watch mode. Use `serve-backend` or `serve-ui` to work on one
layer alone or to attach a debugger.

Local development and tests use Rust optimization level 0 and line tables only for faster builds: panics and backtraces
name files and lines, but a debugger cannot inspect variables. `serve-backend` and the IDE run configuration
`tauri: debug` build the `debugging` profile, with full debug information, in its own `target/debugging` directory.

Use `cargo make dev-editor-optimized` for renderer and viewer work or expensive asset operations: it runs Tauri with the
`dev-optimized` profile (workspace crates at level 1, dependencies at level 3) in its own `target/dev-optimized`
directory, so it never rebuilds what `dev-editor` built. The IDE run configuration `tauri: dev-optimized` does the same.
Profile with `cargo make dev-editor-profiling`: the `profiling` profile builds release code with line tables,
unstripped, in `target/profiling`, so a profiler measures and names the code that ships.

## Task reference

### Development

| Task                   | What it does                                                         |
| ---------------------- | -------------------------------------------------------------------- |
| `dev-editor`           | Runs the editor's backend and UI in watch mode.                      |
| `dev-editor-optimized` | Runs the same watch mode with DLSS and the `dev-optimized` profile.  |
| `dev-editor-profiling` | Runs the same watch mode with DLSS and the `profiling` profile.      |
| `serve-backend`        | Runs the editor's backend without the UI dev server, for a debugger. |
| `serve-ui`             | Runs the Vite UI dev server without the backend.                     |

### Build

| Task                   | What it does                                                                                                            |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `build-cli`            | Builds the CLI in debug mode.                                                                                           |
| `build-cli-release`    | Builds the CLI in release mode.                                                                                         |
| `build-editor`         | Builds the editor in debug mode, without DLSS.                                                                          |
| `build-editor-release` | Builds the editor in release mode, with DLSS, from cleared bundled files. Sets `XRF_BUILD_KIND=optimized` unless set.   |
| `build-game-release`   | Builds the native game and its MCP bridge in release mode, with DLSS.                                                   |
| `package-cli`          | Builds the release CLI and packs it into `target/package/<PACKAGE_NAME>`, a `.zip` on Windows and a `.tar.gz` on Linux. |
| `package-editor`       | Builds the release editor and packs it into `target/package/<PACKAGE_NAME>.zip`.                                        |
| `package-game`         | Builds the release game and its MCP bridge and packs them into `target/package/<PACKAGE_NAME>.zip`.                     |
| `fetch-sdks`           | Fetches the pinned DLSS SDK, Vulkan headers, libclang, DXC, Steam Audio, SDL and Jolt into `.sdks/`.                    |

`package-cli` names the archive `xrf-cli-<os>-x64`, `package-editor` `xrf-editor-windows-x64` and `package-game`
`xrf-game-windows-x64` unless `PACKAGE_NAME` is set. Each archive is laid out as a game install's top level, with no
directory around it, so it extracts straight into a game directory and the three merge there: the executables, native
libraries flat in `bin/`, and every licence and notice in `licenses/`, each named for what it covers (`xrf-LICENSE.txt`,
`<library>-LICENSE*`, `<binary>-rust-crates.txt`). The game and editor archives also ship the renderer's shader
sources in `gamedata/shaders/xrf/`, which modders may override. `package-game` reads the application's Tauri maps for
the libraries it shares and adds `SDL3.dll`; it ships no other game data.
`fetch-sdks` skips anything already at its pinned version, so repeated runs fetch nothing.

### Verification

| Task              | What it does                                                                                        |
| ----------------- | --------------------------------------------------------------------------------------------------- |
| `format`          | Formats the Rust codebase.                                                                          |
| `check-format`    | Checks Rust formatting without writing files.                                                       |
| `lint`            | Runs Clippy on every target of the host's check packages. Fetches the SDKs first.                   |
| `test`            | Runs the check packages' library and binary tests and checks the generated frontend bindings.       |
| `test-derive`     | Runs every derive crate's UI diagnostic snapshots (each crate's `tests/ui.rs`).                     |
| `test-doc`        | Runs the documentation examples of the check packages, READMEs included.                            |
| `test-doc-native` | Runs the documentation examples of the crates Linux leaves out of its check packages.               |
| `install-ui`      | Installs the locked TypeScript dependencies.                                                        |
| `test-ui`         | Runs the tests of every TypeScript workspace member.                                                |
| `verify-ui`       | Installs locked TypeScript dependencies, then typechecks, tests, and lints every workspace member.  |
| `verify`          | Runs the CI-gated suite: format check, lint, workspace tests, derive diagnostics, doc examples, UI. |

The Cargo check tasks build the host's check packages, `CHECK_PACKAGES`, with the features in `CHECK_FEATURES`.
`Makefile.toml` chooses both by host. Every host but Linux checks the whole workspace with DLSS. Linux leaves out the
desktop application, its frontend bindings, the game and the physics, and their features, because it lacks their native
libraries.

Change the scope in `Makefile.toml`. CI follows, because every job runs these tasks: Windows runs `lint`, `test` and
`test-doc-native`, and Linux runs `check-format`, `test`, `test-derive` and `test-doc`.

### Documentation and generated code

| Task                           | What it does                                                                                  |
| ------------------------------ | --------------------------------------------------------------------------------------------- |
| `doc`                          | Generates Rust documentation for workspace members, without dependencies.                     |
| `doc-cli`                      | Generates the CLI command reference from the Clap definitions into `target/doc-commands`.     |
| `generate-typescript-bindings` | Emits the generated TypeScript mirrors and Tauri command bindings.                            |
| `format-typescript-bindings`   | Formats and lints the generated TypeScript bindings.                                          |
| `generate-typescript`          | Regenerates and formats the TypeScript bindings. Use it after changing IPC types or commands. |

### Maintenance

| Task    | What it does                                                          |
| ------- | --------------------------------------------------------------------- |
| `prune` | Removes build output no build takes any more, keeping what is in use. |
| `clean` | Removes workspace build artifacts.                                    |

Cargo keeps every copy of a crate it has built, and a changed dependency or feature set makes new copies of everything
above it, so `target/` grows without end. Run `cargo make prune` when it does: it removes copies a later build replaced
or that need a dependency `Cargo.lock` no longer holds, and output no build has written or built against for 3 days
(`--days <n>` changes that), so a profile left alone that long is built whole again. Add `--dry-run` to list what would
go. A profile being built is left alone.

## Prerequisites

See the [build requirements](./README.md#build-from-source). The editor needs the Rust toolchain, Node.js and
pnpm; the Tauri CLI comes locked with `packages/xrf-editor-ui`. The CLI-only tasks need Rust and Cargo Make.

The renderer's water and rain maps (`crates/xrf-renderer/assets/water`, `assets/rain`) are stored in Git LFS and
compiled into the renderer. Install it before cloning (`git lfs install`), or run `git lfs pull` after: without it the
tree holds pointer files in their place and the renderer's build refuses them.

On Windows the application ships DXC, which D3D12 compiles shader model 6 with: `cargo make fetch-sdks` places the
pinned release in `.sdks/dxc`, and `tauri.windows.conf.json` copies it into `bin/`. Every task that
builds the application fetches it first; a plain `cargo build -p xrf-editor` wants it fetched once.

Every build of the application links Valve's Steam Audio (Apache-2.0, through the `audionimbus` crate) for its
acoustics:

- `cargo make fetch-sdks` places the pinned 4.8.1 library for the platform in `.sdks/steam-audio` (`phonon.dll` and
  `phonon.lib`, `libphonon.dylib` or `libphonon.so`) with Valve's `LICENSE.md` and `THIRDPARTY.md`.
  `.cargo/config.toml` points `STEAMAUDIO_LIB_DIR` there.
- Its bindings need libclang: `.cargo/config.toml` points `LIBCLANG_PATH` at `.sdks/libclang`, the fetched one on
  Windows and a link to the system's elsewhere (Xcode's command line tools, libclang-dev or LLVM).
- The library loads when audio starts. If it is missing or broken, sound plays dry and the Sound panel says why.
  - On Windows every binary delay-loads `phonon.dll`, set in `.cargo/config.toml`. When a `RUSTFLAGS` variable
    replaces those flags, the editor's and the game's build scripts add them back.
  - On macOS those build scripts link it weakly.
  - On Linux the game needs it to start and loads it from the `bin/` directory beside the executable.
  - `tauri.windows.conf.json` and `tauri.macos.conf.json` copy it into `bin/` and its notices into `licenses/`.
- `xrf-audio` builds without it when its `steam-audio` feature is off, playing dry; Linux CI tests it that way.

The native game uses SDL 3 (zlib licence, through the `sdl3` crate) for its window and input, linked against SDL's own
release build, so no C compiler is needed.

- On Windows, `cargo make fetch-sdks` places the pinned 3.4.20 release in `.sdks/sdl3` (`SDL3.dll`, `SDL3.lib` and
  `LICENSE.txt`). `.cargo/config.toml` points `SDL3_LIB_DIR` there for `xrf-game-platform`'s build script. Binaries
  delay-load `SDL3.dll` from the install's `bin/`.

Native libraries load from the install's `bin/` alone; no checkout path is compiled into a binary. A development build
stages them into `target/<profile>/bin/`: the editor through its Tauri maps, the game through its build script (SDL,
DXC, Steam Audio and, with `dlss`, the DLSS runtimes), each copying what `cargo make fetch-sdks` placed in `.sdks/`.

- On macOS SDL comes from the system through pkg-config (`brew install sdl3`, ideally the pinned release).
- Nothing is fetched on Linux, so its CI job skips the `xrf-game` crates.

The game's physics is Jolt through `oxijolt`, linked from its static release libraries. `cargo make fetch-sdks` places
them in `.sdks/jolt` on Windows and Apple silicon, where `.cargo/config.toml` points `JOLTC_LIB_DIR`. Intel Macs and
Linux have none.

### DLSS

The editor upscales with NVIDIA DLSS when built with the `dlss` feature (`cargo build -p xrf-editor --features dlss`),
on an RTX GPU, with either graphics API. NVIDIA ships the SDK only for x86-64 Windows and Linux; on other targets,
including macOS, the feature builds as if off. `dev-editor` and `build-editor` build without it and need none of the
setup below. `build-editor-release`, `dev-editor-optimized`, `dev-editor-profiling`, `lint` and `test` build with it.

- `cargo make fetch-sdks` checks the DLSS SDK and Vulkan's C headers out into `.sdks/`, each pinned to a commit, only
  the files the build reads, and on Windows places LLVM's libclang there for bindgen. Whatever is already there at the
  pinned commit or hash is left alone and said to be up to date, so it fetches nothing on a second run. Every task that
  builds with DLSS runs it first. `.cargo/config.toml` points `DLSS_SDK`, `VULKAN_SDK` and `LIBCLANG_PATH` there; a
  value set in the environment wins.
- Elsewhere than Windows, `.sdks/libclang` links the system's libclang (libclang-dev or LLVM), relinked only when it is
  missing or points at another library, or set `LIBCLANG_PATH`. On Linux the archives are unpacked with `unzip`, which
  must be installed.
- A build with the feature copies `nvngx_dlss.dll` and `nvngx_dlssd.dll` into its profile's `bin/` and NVIDIA's
  `LICENSE.txt` into its `licenses/` (`bin/xrf-editor/tauri.dlss.conf.json`). NVIDIA's licence lets them ship only
  inside the application, under terms as protective as its own, so they are never committed.
- wgpu and naga come from the `xray-forge/xrf-wgpu` fork (`[patch.crates-io]` in `Cargo.toml`): a wgpu release with
  its commits on top: the D3D12 command list a HAL encoder records into exposed, which NGX records DLSS into, with the
  conditions it is safe under; and bottom-level acceleration structures refit in place where they allow and ask for it,
  only from a build laid out as their last one (`blas_refit_shrunk` in its GPU tests). Moving to a newer wgpu means
  rebasing those commits onto its tag in the fork and pinning the new one.

### Tracy

A capture build for [Tracy](https://github.com/wolfpld/tracy) is the `profiling` profile (release code with line
tables) with the editor's `tracy` feature, the renderer's zones, GPU zones and frame marks, built with the `tracy`
profile into a target directory of its own, so switching never rebuilds the others:
`cargo build -p xrf-editor --profile tracy --features tracy,dlss`. Tracy's profiler connects to the running editor.
