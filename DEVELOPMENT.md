# Development commands

Run every task with `cargo make <task>` from the repository root. The root `Makefile.toml` defines all tasks, and each
task runs once for the whole workspace. List them with `cargo make --list-all-steps`.

CI's Windows jobs run the same tasks, so a passing `cargo make verify` means their checks pass too. The desktop tasks
use the Tauri CLI version locked in `packages/xrf-editor-ui`. Besides the toolchains, install only `cargo-make` and, for
the `package-*` tasks, `cargo-about`. `.github/actions/cargo-tools` pins the versions CI uses.

[ENVIRONMENT.md](./ENVIRONMENT.md) describes the environment variables of the binaries and the build.
`crates/xrf-env-flags` generates it. To add a variable, add it to that crate's table instead of reading it with
`std::env`.

## Common workflows

| Goal                                   | Command                           |
| -------------------------------------- | --------------------------------- |
| Develop the editor                     | `cargo make dev-editor`           |
| Develop the editor with optimized Rust | `cargo make dev-editor-optimized` |
| Build the CLI for local use            | `cargo make build-cli`            |
| Build the editor for local use         | `cargo make build-editor`         |
| Build the native game for local use    | `cargo make build-game`           |
| Run the complete pre-push check suite  | `cargo make verify`               |

`dev-editor` starts the Tauri backend and the Vite UI in watch mode. Use `serve-backend` or `serve-ui` to work on one
layer alone or to attach a debugger.

Each kind of development build has its own Cargo profile:

- `dev` is the default for local builds and tests. It uses optimization level 0 and line tables only, for faster builds:
  panics and backtraces name files and lines, but a debugger cannot inspect variables.
- `debugging` adds full debug information, in `target/debugging`. `serve-backend` and the
  [IDE run configurations](#ide-run-configurations) `editor:debug` and `game:debug` use it.
- `dev-optimized` builds workspace crates at level 1 and dependencies at level 3, in `target/dev-optimized`, so it never
  rebuilds what `dev-editor` built. Use it for renderer and viewer work and for expensive asset operations.
  `dev-editor-optimized` and the game's `build-game` and `run-game` use it.
- `profiling` builds release code with line tables, unstripped, in `target/profiling`, so a profiler measures and names
  the code that ships. `dev-editor-profiling` uses it.
- `tracy` is `profiling` in `target/tracy`, for [Tracy](#tracy) captures.

## IDE run configurations

`.run/` holds run configurations for RustRover and other JetBrains IDEs, which show them in one folder for each group:

- `editor`, `game`, `cli` and `docs` hold what concerns that program or the documentation;
- `check` holds the checks of the whole workspace, none of which rewrites a source;
- `maintenance` holds formatting, setup and cleanup.

A configuration is named `<group>:<task>`, where `<task>` is its `cargo make` task without the group's own word:
`editor:dev-optimized` runs `dev-editor-optimized`, and `check:format` runs `check-format`. The one exception is
`docs:rust`, which runs `doc`. As their tasks do, `game:build` and `game:run` use the `dev-optimized` profile, and
`cli:build` and `editor:build` make debug builds.

Five configurations run a command of their own instead of a task:

| Configuration                | What it does                                                                                                    |
| ---------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `editor:debug`               | Runs what `serve-backend` runs, directly through Cargo for the IDE's debugger. Start `editor:serve-ui` first.   |
| `game:debug`                 | Runs the game for the IDE's debugger.                                                                           |
| `cli:run`                    | Runs the CLI.                                                                                                   |
| `editor:clean-dev-optimized` | Removes what the `dev-optimized` profile built of the editor's own crate.                                       |
| `maintenance:format-ui`      | Formats the TypeScript packages and applies their lint fixes, where `maintenance:format` formats the Rust code. |

The debug configurations do not fetch the SDKs. Run `maintenance:fetch-sdks` once before them in a new checkout.

The configurations of the game name no game tree. Add `--root <game tree>` to the end of the command in a copy of your
own: after the task's name for `game:run` and `game:run-tracy`, and after a `--` for `game:debug`.

Add a configuration only for a task worth starting from the IDE often. The rest run from a terminal.

## Task reference

### Development

| Task                    | What it does                                                                                    |
| ----------------------- | ----------------------------------------------------------------------------------------------- |
| `dev-editor`            | Runs the editor's backend and UI in watch mode.                                                 |
| `dev-editor-optimized`  | Runs the same watch mode with DLSS and the `dev-optimized` profile.                             |
| `dev-editor-profiling`  | Runs the same watch mode with DLSS and the `profiling` profile.                                 |
| `serve-backend`         | Runs the editor's backend without the UI dev server, for a debugger.                            |
| `serve-ui`              | Runs the Vite UI dev server without the backend.                                                |
| `run-game`              | Runs the native game with the `dev-optimized` profile, passing it the arguments after the task. |
| `run-game-tracy`        | Runs the native game for a Tracy capture, with the same arguments.                              |
| `run-game-tracy-memory` | Runs it with every allocation and its call stack in the capture. Never use it for timing.       |

For example, `cargo make run-game start all --root <game tree>` starts a new game. With no arguments the game opens on
its menu. See the [game's README](./bin/xrf-game/README.md) for its command line.

### Build

| Task                   | What it does                                                                                                            |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `build-cli`            | Builds the CLI in debug mode.                                                                                           |
| `build-cli-release`    | Builds the CLI in release mode.                                                                                         |
| `build-editor`         | Builds the editor in debug mode, without DLSS. Sets `XRF_BUILD_KIND=development` unless set.                            |
| `build-editor-release` | Builds the editor in release mode, with DLSS, from cleared bundled files. Sets `XRF_BUILD_KIND=optimized` unless set.   |
| `clear-editor-bundle`  | Removes the libraries and licences an earlier release build copied beside the editor. `build-editor-release` runs it.   |
| `build-game`           | Builds the native game and its MCP bridge with the `dev-optimized` profile, with DLSS.                                  |
| `build-game-tracy`     | Builds the native game for a Tracy capture, into `target/tracy`.                                                        |
| `build-game-release`   | Builds the native game and its MCP bridge in release mode, with DLSS.                                                   |
| `package-cli`          | Builds the release CLI and packs it into `target/package/<PACKAGE_NAME>`, a `.zip` on Windows and a `.tar.gz` on Linux. |
| `package-editor`       | Builds the release editor and packs it into `target/package/<PACKAGE_NAME>.zip`. Windows only.                          |
| `package-game`         | Builds the release game and its MCP bridge and packs them, with their symbols in a second archive. Windows only.        |
| `fetch-sdks`           | Fetches the pinned DLSS SDK, NVAPI and Vulkan headers, libclang, DXC, Steam Audio, SDL and Jolt into `.sdks/`.          |

`PACKAGE_NAME` defaults to `xrf-cli-<os>-x64`, `xrf-editor-windows-x64` or `xrf-game-windows-x64`.

Each archive is laid out as a game install's top level, with no directory around it. It extracts straight into a game
directory, and the three archives merge there:

- the executables at the top level;
- native libraries flat in `bin/`;
- licences and notices in `licenses/`, each named for what it covers (`xrf-LICENSE.txt`, `<library>-LICENSE*`,
  `<binary>-rust-crates.txt`);
- in the game and editor archives, the renderer's shader sources in `gamedata/shaders/xrf/`, which modders may override.

`package-game` reads the application's Tauri maps for the libraries the two share and adds `SDL3.dll`. It ships no other
game data.

It also packs `<PACKAGE_NAME>-symbols.zip`, for [reading a crash of a packaged game](#crashes-of-a-packaged-game).

`fetch-sdks` skips anything already at its pinned version, so repeated runs fetch nothing. What it fetches depends on
the platform; see [Native libraries](#native-libraries).

### Crashes of a packaged game

A packaged game ships without its symbols, so the backtrace in its crash report holds addresses instead of function
names. The symbols archive of the same build names them. It holds both executables, each with its `.pdb`.

1. Get the archive of the crashed build, and extract it. The `nightly` release has the newest build's. An earlier
   build's is kept for 90 days by the workflow run that the report names as `CI run`; an optimized build's is
   `optimized-windows-game-symbols`:

   ```powershell
   gh run download <run> -n xrf-game-symbols
   ```

2. Read the report's directory with it, on any system:

   ```powershell
   xrf-cli crash info <report directory> --symbols <extracted archive>
   ```

It prints the crashed thread's calls with their files and lines, and `--threads` prints every thread's. Use it for a
freeze, where the stuck thread may wait for another one. Symbols of another build are refused with a warning. Visual
Studio and WinDbg open the directory's `crash.dmp` too, with the extracted archive as the symbol path.

A report without a `crash.dmp` leaves only the addresses in its `report.txt`. Look each up with LLVM's symbolizer, where
`<offset>` is the frame's address, less the address in `program loaded at`, less 1, because a frame holds the address
after its call. It cannot tell the symbols of another build, and prints wrong names for them:

```powershell
llvm-symbolizer --relative-address --obj=xrf-game.exe <offset>
```

### Verification

| Task              | What it does                                                                                        |
| ----------------- | --------------------------------------------------------------------------------------------------- |
| `format`          | Formats the Rust codebase.                                                                          |
| `check-format`    | Checks Rust formatting without writing files.                                                       |
| `lint`            | Runs Clippy on every target of the host's check packages.                                           |
| `test`            | Runs the check packages' library and binary tests and checks the generated frontend bindings.       |
| `test-derive`     | Runs every derive crate's UI diagnostic snapshots (each crate's `tests/ui.rs`).                     |
| `test-doc`        | Runs the documentation examples of the check packages, READMEs included.                            |
| `test-doc-native` | Runs the documentation examples of the crates Linux leaves out of its check packages.               |
| `install-ui`      | Installs the locked TypeScript dependencies.                                                        |
| `test-ui`         | Runs the tests of every TypeScript workspace member.                                                |
| `verify-ui`       | Installs locked TypeScript dependencies, then typechecks, tests, and lints every workspace member.  |
| `verify`          | Runs the CI-gated suite: format check, lint, tests, derive diagnostics, doc examples, UI, doc site. |

To check one application while you work on it, use its own tasks. They leave out the documentation examples, which
`test-doc` runs, and do not replace `verify` before a push.

| Task           | What it does                                                                               |
| -------------- | ------------------------------------------------------------------------------------------ |
| `check-cli`    | Runs `test-cli` and `lint-cli`: the tests and Clippy of the `xrf-cli` crates.              |
| `check-editor` | Runs `test-editor` and `lint-editor`: the same for the `xrf-editor` crates, with DLSS.     |
| `check-game`   | Runs `test-game` and `lint-game`: the same for the `xrf-game` crates, MCP bridge and wire. |

The Cargo check tasks fetch the SDKs first. They build the host's check packages, `CHECK_PACKAGES`, with the features in
`CHECK_FEATURES`. `Makefile.toml` chooses both by host. Every host but Linux checks the whole workspace with DLSS. Linux
leaves out the desktop application, its frontend bindings, the game and the physics, and their features, because it
lacks their native libraries.

Change the scope in `Makefile.toml`. CI follows, because its Rust jobs run these tasks: Windows runs `lint`, `test` and
`test-doc-native`, and Linux runs `check-format`, `test`, `test-derive` and `test-doc`.

### Documentation and generated code

| Task                           | What it does                                                                                  |
| ------------------------------ | --------------------------------------------------------------------------------------------- |
| `doc`                          | Generates Rust documentation for workspace members, without dependencies.                     |
| `generate-docs`                | Regenerates the descriptions that the documentation site's reference is written from.         |
| `generate-docs-cli`            | Regenerates the description of the CLI's commands from their Clap definitions.                |
| `generate-docs-game`           | Regenerates the description of the game with `xrf-game help --json`.                          |
| `dev-docs`                     | Runs the documentation site's dev server. Search works only in the built site.                |
| `build-docs`                   | Builds the documentation site and its search index. A broken link fails the task.             |
| `serve-docs`                   | Builds the documentation site and serves it as it is deployed.                                |
| `generate-typescript-bindings` | Emits the generated TypeScript mirrors and Tauri command bindings.                            |
| `format-typescript-bindings`   | Formats and lints the generated TypeScript bindings.                                          |
| `generate-typescript`          | Regenerates and formats the TypeScript bindings. Use it after changing IPC types or commands. |
| `export-helper-icons`          | Exports the Material icons that the renderer's helper icon manifest names.                    |
| `generate-helper-icons`        | Exports the helper icons and rasterizes them into the renderer's bundled atlas.               |

The documentation site is `packages/xrf-docs`. The `Deploy docs` workflow publishes it from `main`. It runs only when
someone starts it.

- `pages/` holds the pages written by hand, as Markdown.
- `descriptions/` holds what the CLI and the game say of themselves, as JSON. `src/reference/` writes the reference from
  it while the site builds.
- To add text of your own to a page of the reference, create the file of its address in `pages/` and put
  `<!-- @reference -->` where the generated part goes, its title included. The build fails when the mark is missing.
- Restart `dev-docs` after `generate-docs` or a new page there: it reads both as it starts.

### Maintenance

| Task    | What it does                                      |
| ------- | ------------------------------------------------- |
| `prune` | Removes build output that no build uses any more. |
| `clean` | Removes workspace build artifacts.                |

Cargo keeps every copy of a crate it has built, and a changed dependency or feature set makes new copies of everything
above it, so `target/` keeps growing. Run `cargo make prune` when it does. It removes:

- copies that a later build replaced;
- copies that need a dependency `Cargo.lock` no longer holds;
- output that no build has written or built against for 3 days, or for `--days <n>`. A profile left alone that long is
  built whole again.

Add `--dry-run` to list what would go. A profile being built is left alone.

## Prerequisites

See the [build requirements](./README.md#build-from-source). The editor needs the Rust toolchain, Node.js and pnpm; the
Tauri CLI comes locked with `packages/xrf-editor-ui`. `build-cli` and `build-cli-release` need only Rust and Cargo Make.
Every task that runs `fetch-sdks` or packs an archive also needs Node.js.

The renderer's water and rain maps (`crates/xrf-renderer/assets/water`, `assets/rain`) are stored in Git LFS and
compiled into the renderer. Install Git LFS before cloning (`git lfs install`), or run `git lfs pull` after. Without it
the tree holds pointer files in their place, and the renderer's build refuses them. The images and videos of the
documentation site (`packages/xrf-docs/public/images`) are in Git LFS too, and `build-docs` refuses pointers as well.

On Linux `xrf-audio` builds against the ALSA headers (`libasound2-dev` on Debian and Ubuntu), and `fetch-sdks` unpacks
archives with `unzip`. Install both.

## Native libraries

`cargo make fetch-sdks` places the pinned native libraries in `.sdks/`, and `.cargo/config.toml` points the build there
through environment variables. A value set in the environment wins.

Binaries load native libraries from the install's `bin/` alone; no checkout path is compiled into a binary. A
development build stages them into `target/<profile>/bin/`, copying what `fetch-sdks` placed in `.sdks/`. The editor
does this through its Tauri maps, the game through its build script (SDL, DXC, Steam Audio and, with `dlss`, the DLSS
runtimes).

### DXC

On Windows the application ships DXC, with which D3D12 compiles shader model 6. `fetch-sdks` places the pinned release
in `.sdks/dxc`, and `tauri.windows.conf.json` copies it into `bin/`. Every task that builds the application fetches it
first; before a plain `cargo build -p xrf-editor`, run `fetch-sdks` once.

### Steam Audio

Every build of the application and the game links Valve's Steam Audio (Apache-2.0, through the `audionimbus` crate) for
its acoustics:

- `fetch-sdks` places the pinned 4.8.1 library for the platform in `.sdks/steam-audio` (`phonon.dll` and `phonon.lib`,
  `libphonon.dylib` or `libphonon.so`) with Valve's `LICENSE.md` and `THIRDPARTY.md`. `STEAMAUDIO_LIB_DIR` points there.
- Its bindings need libclang. `LIBCLANG_PATH` points at `.sdks/libclang`: the fetched one on Windows, and elsewhere a
  link to the system's (Xcode's command line tools, libclang-dev or LLVM). `fetch-sdks` relinks it only when the link is
  missing or points at another library.
- The library loads when audio starts. If it is missing or broken, sound plays dry and the Sound panel says why.
  - On Windows every binary delay-loads `phonon.dll`, set in `.cargo/config.toml`. When a `RUSTFLAGS` variable replaces
    those flags, the editor's and the game's build scripts add them back.
  - On macOS those build scripts link it weakly.
  - On Linux the game needs it to start and loads it from the `bin/` directory beside the executable.
- `tauri.windows.conf.json` and `tauri.macos.conf.json` copy it into `bin/` and its notices into `licenses/`.
- `xrf-audio` builds without it when its `steam-audio` feature is off, playing dry; Linux CI tests it that way.

### SDL

The native game uses SDL 3 (zlib licence, through the `sdl3` crate) for its window and input. It links SDL's own release
build, so no C compiler is needed.

- On Windows, `fetch-sdks` places the pinned 3.4.20 release in `.sdks/sdl3` (`SDL3.dll`, `SDL3.lib` and `LICENSE.txt`).
  `SDL3_LIB_DIR` points there for `xrf-game-platform`'s build script. Binaries delay-load `SDL3.dll` from the install's
  `bin/`.
- On macOS SDL comes from the system through pkg-config (`brew install sdl3`, ideally the pinned release).
- On Linux no SDL is fetched, so the CI job skips the `xrf-game` crates.

### Jolt

The game's physics is Jolt through `oxijolt`, linked from its static release libraries. `fetch-sdks` places them in
`.sdks/jolt` on Windows and Apple silicon, and `JOLTC_LIB_DIR` points there. Intel Macs and Linux have none.

### DLSS

The editor upscales with NVIDIA DLSS when built with the `dlss` feature (`cargo build -p xrf-editor --features dlss`),
on an RTX GPU, with either graphics API. The game has the feature on by default. NVIDIA ships the SDK only for x86-64
Windows and Linux; on other targets, including macOS, the feature builds as if off.

`dev-editor` and `build-editor` build without it. `build-editor-release`, `dev-editor-optimized`,
`dev-editor-profiling`, the editor's own check tasks and, on every host but Linux, `lint` and `test` build with it.

- `fetch-sdks` checks the DLSS SDK and Vulkan's C headers out into `.sdks/`, each pinned to a commit, with only the
  files the build reads. bindgen generates the bindings with the same libclang as for [Steam Audio](#steam-audio). Every
  task that builds with DLSS runs it first. `DLSS_SDK`, `VULKAN_SDK` and `LIBCLANG_PATH` point there.
- A build with the feature copies `nvngx_dlss.dll` and `nvngx_dlssd.dll` into its profile's `bin/` and NVIDIA's
  `LICENSE.txt` into its `licenses/` (`bin/xrf-editor/tauri.dlss.conf.json`). NVIDIA's licence lets them ship only
  inside the application, under terms as protective as its own, so they are never committed.

### The wgpu fork

wgpu and naga come from the `xray-forge/xrf-wgpu` fork (`[patch.crates-io]` in `Cargo.toml`), which adds these commits
to a wgpu release:

- The D3D12 command list that a HAL encoder records is exposed, with the conditions for using it safely. NGX records
  DLSS into it.
- Bottom-level acceleration structures that allow it can be refit in place on request, but only from a build with the
  same layout as their last one (`blas_refit_shrunk` in the fork's GPU tests).

To move to a newer wgpu, rebase those commits onto its tag in the fork and pin the new commit.

## Tracy

A capture build for [Tracy](https://github.com/wolfpld/tracy) uses the `tracy` profile and the `tracy` feature, which
records every crate's zones, the renderer's GPU zones and frame marks. The profile has its own target directory, so
switching never rebuilds the others.

- For the editor, run `cargo build -p xrf-editor --profile tracy --features tracy,dlss`.
- For the game, run `cargo make build-game-tracy` or `cargo make run-game-tracy`.

Connect Tracy's profiler to the running program. The `tracy-memory` feature also records every allocation with its call
stack, to find what holds memory.
