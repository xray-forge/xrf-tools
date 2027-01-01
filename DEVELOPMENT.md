# Development guide

This guide is for people who change XRF Tools. It covers the setup, the tasks that build and check the programs, and the
native libraries they use. To only build the programs, follow the [README](./README.md#build-from-source).

Every task runs with `cargo make <task>` from the root of the repository. `Makefile.toml` defines the tasks, and each
one runs once for the whole workspace. `cargo make --list-all-steps` lists them.

## Prerequisites

Start with the [build prerequisites](./README.md#prerequisites) in the README. What else you need depends on the task:

| Task or platform                        | Also needs                                                                               |
| --------------------------------------- | ---------------------------------------------------------------------------------------- |
| Tasks of the editor and the UI          | Node.js and pnpm. The Tauri CLI comes with the dependencies of `packages/xrf-editor-ui`. |
| Tasks that run `fetch-sdks`             | Node.js. On Linux, also `unzip`.                                                         |
| `package-*`                             | Node.js and [cargo-about](https://github.com/EmbarkStudios/cargo-about).                 |
| Any build on Linux                      | The ALSA headers, `libasound2-dev` on Debian and Ubuntu.                                 |
| Builds with Steam Audio, Linux or macOS | libclang: `libclang-dev` or LLVM on Linux, Xcode's command line tools on macOS.          |
| The game on macOS                       | SDL 3, from `brew install sdl3`.                                                         |

`build-cli` and `build-cli-release` need only Rust, Cargo Make and, on Linux, the ALSA headers.

`.github/actions/cargo-tools` pins the versions of Cargo Make and cargo-about that CI installs.

### Git LFS

These files are stored in Git LFS:

- the renderer's water and rain maps, in `crates/xrf-renderer-features/assets/water` and
  `crates/xrf-renderer-features/assets/rain`, which are compiled into the renderer;
- the images and videos of the documentation site, in `packages/xrf-docs/public/images`.

Run `git lfs install` before you clone the repository, or `git lfs pull` in an existing clone. Without Git LFS, the
checkout holds small pointer files instead. The renderer's build and `build-docs` both stop when they find one.

## Common tasks

| Goal                                   | Command                           |
| -------------------------------------- | --------------------------------- |
| Develop the editor                     | `cargo make dev-editor`           |
| Develop the editor with optimized Rust | `cargo make dev-editor-optimized` |
| Build the CLI for local use            | `cargo make build-cli`            |
| Build the editor for local use         | `cargo make build-editor`         |
| Build the native game for local use    | `cargo make build-game`           |
| Check one program while you work on it | `cargo make check-<program>`      |
| Run the complete checks before a push  | `cargo make verify`               |

`dev-editor` runs the Tauri backend and the Vite UI in watch mode. To work on one of them alone, or to attach a
debugger, use `serve-backend` or `serve-ui`.

## Build profiles

Each kind of development build has its own Cargo profile and its own directory, so switching between them does not
rebuild the others.

| Profile         | Optimization                           | Debug information | Directory              | Used by                                          |
| --------------- | -------------------------------------- | ----------------- | ---------------------- | ------------------------------------------------ |
| `dev`           | None                                   | Line tables       | `target/debug`         | Local builds and tests                           |
| `debugging`     | None                                   | Full              | `target/debugging`     | `serve-backend`, `editor:debug`, `game:debug`    |
| `dev-optimized` | Level 1 for our crates, 3 for the rest | Line tables       | `target/dev-optimized` | `dev-editor-optimized`, `build-game`, `run-game` |
| `profiling`     | As in a release                        | Line tables       | `target/profiling`     | `dev-editor-profiling`                           |
| `tracy`         | As in a release                        | Line tables       | `target/tracy`         | [Tracy](#tracy) captures                         |

- **Line tables** keep builds fast. Panics and backtraces name files and lines, but a debugger cannot inspect variables.
  Use `debugging` for that.
- **`dev-optimized`** suits work on the renderer and the viewers, and slow operations on assets.
- **`profiling`** is not stripped, so a profiler measures the code that ships and can name its functions.

`editor:debug` and `game:debug` are [IDE run configurations](#ide-run-configurations).

## IDE run configurations

`.run/` holds run configurations for RustRover and other JetBrains IDEs. The IDE shows them in six folders:

- `editor`, `game`, `cli` and `docs` are for one program, or for the documentation;
- `check` is for checks of the whole workspace, and none of them changes source files;
- `maintenance` is for formatting, setup and cleanup.

A configuration is named `<folder>:<task>`. The second part is the `cargo make` task without the folder's own word:
`editor:dev-optimized` runs `dev-editor-optimized`, and `check:format` runs `check-format`. The one exception is
`docs:rust`, which runs `doc`.

Five configurations run their own command instead of a task:

| Configuration                | What it does                                                                                         |
| ---------------------------- | ---------------------------------------------------------------------------------------------------- |
| `editor:debug`               | Runs the same program as `serve-backend`, in a way the IDE can debug. Start `editor:serve-ui` first. |
| `game:debug`                 | Runs the game in a way the IDE can debug.                                                            |
| `cli:run`                    | Runs the CLI.                                                                                        |
| `editor:clean-dev-optimized` | Removes the `dev-optimized` build of the editor's own crate.                                         |
| `maintenance:format-ui`      | Formats the TypeScript packages and applies lint fixes. `maintenance:format` formats the Rust code.  |

- **In a new checkout**, run `maintenance:fetch-sdks` once before you use `editor:debug` or `game:debug`, which do not
  fetch the SDKs themselves.
- **To run the game on your game data**, copy its configuration and add `--root <game tree>` to the end of the command.
  In `game:debug`, put `--` before it.
- **To add a configuration**, choose a task that people start from the IDE often. Leave the others to the terminal.

## Task reference

### Setup

| Task         | What it does                                                                                                    |
| ------------ | --------------------------------------------------------------------------------------------------------------- |
| `install-ui` | Installs the locked TypeScript dependencies.                                                                    |
| `fetch-sdks` | Downloads the pinned [native libraries](#native-libraries) and headers into `.sdks/`. Skips what is up to date. |

The tasks that need them run both on their own.

### Development

| Task                    | What it does                                                                      |
| ----------------------- | --------------------------------------------------------------------------------- |
| `dev-editor`            | Runs the editor's backend and UI in watch mode.                                   |
| `dev-editor-optimized`  | Does the same with DLSS and the `dev-optimized` profile.                          |
| `dev-editor-profiling`  | Does the same with DLSS and the `profiling` profile.                              |
| `serve-backend`         | Runs the editor's backend for a debugger, without the UI dev server.              |
| `serve-ui`              | Runs the UI dev server, without the backend.                                      |
| `run-game`              | Runs the native game with the `dev-optimized` profile.                            |
| `run-game-tracy`        | Runs the native game for a [Tracy](#tracy) capture.                               |
| `run-game-tracy-memory` | Also records every allocation with its call stack. Do not use it to measure time. |

The `run-game` tasks pass their arguments to the game. This starts a new game:

```powershell
cargo make run-game start all --root <game tree>
```

`<game tree>` is a `gamedata` directory made for the game. Without arguments, the game opens its menu. The
[game's README](./bin/xrf-game/README.md) describes its command line.

### Build

| Task                   | What it does                                                                               |
| ---------------------- | ------------------------------------------------------------------------------------------ |
| `build-cli`            | Builds the CLI in debug mode.                                                              |
| `build-cli-release`    | Builds the CLI in release mode.                                                            |
| `build-editor`         | Builds the editor in debug mode, without DLSS.                                             |
| `build-editor-release` | Builds the editor in release mode, with DLSS. Runs `clear-editor-bundle` first.            |
| `clear-editor-bundle`  | Removes the libraries and licences that an earlier release build copied beside the editor. |
| `build-game`           | Builds the native game and its MCP bridge with the `dev-optimized` profile and DLSS.       |
| `build-game-tracy`     | Builds the native game for a [Tracy](#tracy) capture.                                      |
| `build-game-release`   | Builds the native game and its MCP bridge in release mode, with DLSS.                      |

`build-editor` sets `XRF_BUILD_KIND` to `development`, and `build-editor-release` sets it to `optimized`. A value that
is already set is kept.

[ENVIRONMENT.md](./ENVIRONMENT.md) describes this and every other environment variable of the programs and the build. It
is generated from a table in `crates/xrf-env-flags`. To add a variable, add it to that table instead of reading it with
`std::env`.

### Packaging

| Task             | Platforms      | What it does                                                                                  |
| ---------------- | -------------- | --------------------------------------------------------------------------------------------- |
| `package-cli`    | Windows, Linux | Builds and packs the release CLI, as a `.zip` on Windows and a `.tar.gz` on Linux.            |
| `package-editor` | Windows        | Builds and packs the release editor.                                                          |
| `package-game`   | Windows        | Builds and packs the release game with its MCP bridge, and their symbols in a second archive. |

The archives are written to `target/package` under the name in `PACKAGE_NAME`. The default names are
`xrf-cli-<os>-x64`, `xrf-editor-windows-x64` and `xrf-game-windows-x64`. The symbols archive adds `-symbols` to the
name, and is needed to [read a crash of a packaged game](#crashes-of-a-packaged-game).

An archive has the layout of an installed game, with no directory around it. All three can be extracted into the same
game directory:

- the programs are at the top level;
- native libraries are in `bin/`;
- licences and notices are in `licenses/`, each named after what it covers: `xrf-LICENSE.txt`, `<library>-LICENSE*` and
  `<program>-rust-crates.txt`;
- the archives of the editor and the game also hold the renderer's shader sources, in `gamedata/shaders/xrf/`. Modders
  can override them.

`package-game` takes the libraries it shares with the editor from the editor's Tauri configuration, and adds `SDL3.dll`.
Its archive contains no game data except the shaders.

### Checks

These tasks check one program while you work on it. They do not run the documentation examples and do not replace
`verify`.

| Task           | What it does                                                                                   |
| -------------- | ---------------------------------------------------------------------------------------------- |
| `check-cli`    | Runs the tests (`test-cli`) and Clippy (`lint-cli`) on the crates of the CLI.                  |
| `check-editor` | Runs `test-editor` and `lint-editor` on the crates of the editor, with DLSS.                   |
| `check-game`   | Runs `test-game` and `lint-game` on the crates of the game, its MCP bridge and their protocol. |

These tasks check the whole workspace:

| Task              | What it does                                                                                      |
| ----------------- | ------------------------------------------------------------------------------------------------- |
| `verify`          | Runs `check-format`, `lint`, `test`, `test-derive`, `test-doc`, `verify-ui` and `build-docs`.     |
| `format`          | Formats the Rust code.                                                                            |
| `check-format`    | Checks the format of the Rust code without changing it.                                           |
| `lint`            | Runs Clippy. Warnings fail the task.                                                              |
| `test`            | Runs the library and binary tests, and checks that the generated TypeScript bindings are current. |
| `test-derive`     | Checks the compiler messages of the derive macros, in the `tests/ui.rs` of each derive crate.     |
| `test-doc`        | Runs the documentation examples, with those in READMEs.                                           |
| `test-doc-native` | Runs the documentation examples of the crates that are not checked on Linux.                      |
| `test-ui`         | Runs the tests of the TypeScript packages.                                                        |
| `verify-ui`       | Installs the TypeScript dependencies, then checks the types, tests and lint of the packages.      |

`lint` and the `test` tasks for Rust fetch the SDKs first. `CHECK_PACKAGES` and `CHECK_FEATURES` in `Makefile.toml` set
what they build:

- **On Windows and macOS** they check the whole workspace, with DLSS.
- **On Linux** they leave out the editor, its TypeScript bindings, the game and the physics, because their native
  libraries are missing there. They also leave out the crash dump crate, which is empty on Linux.

CI runs the same tasks, so a change to these variables applies there too. Its Windows job runs `lint`, `test` and
`test-doc-native`. Its Linux job runs `check-format`, `test`, `test-derive` and `test-doc`. Another job checks the
TypeScript packages and the documentation site.

### Documentation

| Task                 | What it does                                                                       |
| -------------------- | ---------------------------------------------------------------------------------- |
| `dev-docs`           | Runs the dev server of the documentation site, without search.                     |
| `build-docs`         | Builds the documentation site with its search index. A broken link fails the task. |
| `serve-docs`         | Builds the documentation site and serves it as it is deployed.                     |
| `generate-docs`      | Runs `generate-docs-cli` and `generate-docs-game`.                                 |
| `generate-docs-cli`  | Updates the description of the CLI from its Clap definitions.                      |
| `generate-docs-game` | Updates the description of the game from `xrf-game help --json`.                   |
| `doc`                | Generates the Rust documentation of the workspace, without its dependencies.       |

The documentation site is in `packages/xrf-docs`:

- `pages/` holds the pages written by hand, as Markdown.
- `descriptions/` holds the generated descriptions of the CLI and the game, as JSON. The site's build creates the
  reference pages from them, with the code in `src/reference/`.

To add your own text to a reference page, create a file in `pages/` with the same address as the page. Write
`<!-- @reference -->` where the generated part, including its title, belongs. The build fails without this mark.

`dev-docs` reads the descriptions and the list of these files only when it starts. Restart it after you run
`generate-docs` or add such a file.

To publish the site, start the `Deploy docs` workflow by hand. It always publishes `main`.

### Generated code

| Task                           | What it does                                                                                |
| ------------------------------ | ------------------------------------------------------------------------------------------- |
| `generate-typescript`          | Updates and formats the TypeScript bindings. Run it after you change IPC types or commands. |
| `generate-typescript-bindings` | Only writes the bindings: the TypeScript types and the Tauri commands.                      |
| `format-typescript-bindings`   | Only formats the bindings and applies lint fixes.                                           |
| `generate-helper-icons`        | Exports the renderer's helper icons and draws them into its atlas.                          |
| `export-helper-icons`          | Only exports the icons: the Material icons that the renderer's manifest names.              |

### Maintenance

| Task    | What it does                                     |
| ------- | ------------------------------------------------ |
| `prune` | Removes build output that no current build uses. |
| `clean` | Removes all build output.                        |

Cargo keeps every copy of a crate that it has built, so `target/` keeps growing. `cargo make prune` removes:

- copies that a later build replaced;
- copies that need a dependency no longer in `Cargo.lock`;
- output that no build has used for 3 days. Set another limit with `--days <n>`.

A profile that you have not used for that long is rebuilt from the start next time. A profile that is being built is
skipped. Add `--dry-run` to list what would be removed.

## Crashes of a packaged game

A packaged game does not contain its symbols, so its crash reports show addresses instead of function names. The symbols
archive of the same build turns them into names. It holds both programs of the package with their `.pdb` files.

1. Get the symbols archive of the build that crashed:
   - **The newest build:** download it from the
     [nightly release](https://github.com/xray-forge/xrf-tools/releases/tag/nightly).
   - **An earlier build:** download it from the workflow run that the report names as `CI run`. It is kept there for 90
     days.

     ```powershell
     gh run download <run> -n xrf-game-symbols
     ```

     For an optimized build, the name is `optimized-windows-game-symbols`.

2. Extract the archive.
3. Read the report. This works on any system:

   ```powershell
   xrf-cli crash info <report directory> --symbols <extracted archive>
   ```

The command prints the calls of the crashed thread with their files and lines. If the archive is from another build, it
prints a warning and does not use the symbols. For a freeze, add `--threads` to print every thread, because the stuck
thread can be waiting for another one.

You can also open `crash.dmp` from the report in Visual Studio or WinDbg, with the extracted archive as the symbol path.

### Reports without a dump

If a report has no `crash.dmp`, only the addresses in its `report.txt` are left. Look up each one with LLVM's
symbolizer:

```powershell
llvm-symbolizer --relative-address --obj=xrf-game.exe <offset>
```

To get `<offset>`, subtract the address in `program loaded at` from the address of the frame, then subtract 1. The last
step is needed because a frame holds the address after its call.

The symbolizer cannot tell whether the symbols are from another build. If they are, the names it prints are wrong.

## Native libraries

`fetch-sdks` places pinned versions of the native libraries in `.sdks/`:

| Library                     | Used for                          | Windows | macOS              | Linux           |
| --------------------------- | --------------------------------- | ------- | ------------------ | --------------- |
| [DXC](#dxc)                 | Shaders on Direct3D 12            | Fetched | Not used           | Not used        |
| [Steam Audio](#steam-audio) | Acoustics                         | Fetched | Fetched            | Fetched         |
| [SDL](#sdl)                 | Window and input of the game      | Fetched | From the system    | Not available   |
| [Jolt](#jolt)               | Physics of the game               | Fetched | Apple silicon only | Not available   |
| [DLSS](#dlss)               | Upscaling on NVIDIA RTX GPUs      | Fetched | Not available      | Fetched         |
| libclang                    | Generating bindings at build time | Fetched | From the system    | From the system |

It also fetches the headers of Vulkan, which DLSS needs, and of NVAPI, which the renderer's bindings are checked
against.

`.cargo/config.toml` points the build to `.sdks/` through environment variables. A variable that you set yourself takes
precedence.

Programs load native libraries only from the `bin/` directory of their installation. A development build copies them
from `.sdks/` into `target/<profile>/bin/`. The editor does this through its Tauri configuration, and the game through
its build script.

### DXC

All three programs ship DXC on Windows. Direct3D 12 needs it to compile shaders for shader model 6. `fetch-sdks` places
it in `.sdks/dxc`, and `tauri.windows.conf.json` adds it to the editor.

Every task that builds the editor fetches DXC first. Before you run `cargo build -p xrf-editor` yourself, run
`fetch-sdks` once.

### Steam Audio

The editor and the game always link Valve's Steam Audio, licensed under Apache-2.0, through the `audionimbus` crate.

- **Files:** `fetch-sdks` places version 4.8.1 with Valve's licence and notices in `.sdks/steam-audio`.
  `STEAMAUDIO_LIB_DIR` points there. `tauri.windows.conf.json` and `tauri.macos.conf.json` add them to the editor.
- **Bindings:** the build generates them with libclang, from the directory in `LIBCLANG_PATH`. It is `.sdks/libclang`,
  which holds the fetched library on Windows and a link to the system's library elsewhere. `fetch-sdks` updates the link
  when it is missing or points to another library.
- **Loading:** the library is loaded when audio starts. If it is missing or damaged, sound plays without acoustics, and
  the Sound panel shows the reason.
  - On Windows, `.cargo/config.toml` makes every program load `phonon.dll` late. A `RUSTFLAGS` variable replaces those
    flags, so the build scripts of the editor and the game add them again.
  - On macOS, the same build scripts link the library weakly.
  - On Linux, the game does not start without the library, and loads it from `bin/` beside the program.
- **Building without it:** turn off the `steam-audio` feature of `xrf-audio`. Sound then plays without acoustics. CI
  tests this on Linux.

### SDL

The game uses SDL 3, under the zlib licence, through the `sdl3` crate. It links a build published by the SDL project, so
you do not need a C compiler.

- **Windows:** `fetch-sdks` places version 3.4.20 in `.sdks/sdl3`. `SDL3_LIB_DIR` points there for the build script of
  `xrf-game-platform`. Programs load `SDL3.dll` late, from `bin/`.
- **macOS:** pkg-config finds the system's SDL. Install it with `brew install sdl3`, in the same version if possible.
- **Linux:** SDL is not fetched, so CI skips the crates of the game.

### Jolt

The game's physics uses Jolt through the `oxijolt` crate, linked from its published static libraries. `fetch-sdks`
places them in `.sdks/jolt` on Windows and on Macs with Apple silicon, and `JOLTC_LIB_DIR` points there. There are none
for Intel Macs and Linux.

### DLSS

The `dlss` feature adds NVIDIA DLSS. It needs an RTX GPU and works with both graphics APIs. NVIDIA publishes the SDK
only for Windows and Linux on x86-64. On other systems, the feature has no effect.

The game has the feature on by default. For the editor it depends on the task:

| With DLSS                                                              | Without DLSS                 |
| ---------------------------------------------------------------------- | ---------------------------- |
| `build-editor-release`, `dev-editor-optimized`, `dev-editor-profiling` | `build-editor`, `dev-editor` |
| `check-editor`, and `lint` and `test` except on Linux                  | `serve-backend`              |

To build the editor with it yourself, run `fetch-sdks`, then `cargo build -p xrf-editor --features dlss`.

- **Files:** `fetch-sdks` checks out the SDK and the Vulkan headers at pinned commits, with only the files that the
  build reads. `DLSS_SDK` and `VULKAN_SDK` point to them. The bindings are generated with the same libclang as those of
  [Steam Audio](#steam-audio).
- **Libraries:** on Windows, the build copies `nvngx_dlss.dll` and `nvngx_dlssd.dll` into the `bin/` of its profile, and
  NVIDIA's licence into `licenses/`. `bin/xrf-editor/tauri.dlss.conf.json` lists them for the editor.
- **Licence:** NVIDIA allows these libraries to be distributed only inside an application, under terms that protect them
  as well as its own do. Never commit them.

### The wgpu fork

wgpu and naga come from the [xrf-wgpu](https://github.com/xray-forge/xrf-wgpu) fork, set in `[patch.crates-io]` in
`Cargo.toml`. The fork starts from a commit of wgpu's `trunk` branch and adds what the programs need on top of it:

- **DLSS:** access to the Direct3D 12 command list that an encoder records, with the conditions for using it safely.
  DLSS is recorded into that list.
- **Ray tracing:** updates of a bottom-level acceleration structure in place. The structure must allow it, the build
  must ask for it, and the last build must have the same layout. A rebuilt top-level structure processes only the
  instances that changed.
- **Shaders:** uniforms and read-only buffers are read where they are instead of being copied, on Metal and Vulkan. Ray
  queries on Metal can cull triangles by the side they face.
- **Direct3D 12:** compiled shaders are kept between runs, and indirect draws can run without wgpu's validation.

It also fixes errors in wgpu that the programs run into. The history of the fork lists every change.

To move to a newer wgpu, apply the commits of the fork to the new release tag or `trunk` commit. Then pin the new commit
in every entry of `[patch.crates-io]`. The crates of the wgpu family can change between versions, so add an entry for
each one in `Cargo.lock`.

## Tracy

[Tracy](https://github.com/wolfpld/tracy) shows where the time of a frame goes. A capture build uses the `tracy` profile
and the `tracy` feature, and records the zones of every crate, the GPU zones of the renderer and the frames.

1. Build the program:
   - **Game:** `cargo make build-game-tracy`, or `cargo make run-game-tracy` to also start it.
   - **Editor:** `cargo build -p xrf-editor --profile tracy --features tracy,dlss`.
2. Start the program, and connect Tracy's profiler to it.

To find what holds memory, use the `tracy-memory` feature, which also records every allocation with its call stack. For
the game, run `cargo make run-game-tracy-memory`. Do not use it to measure time.
