# xrf-game-server

Runs games with no window: mounts the tree, opens, runs, records, replays and saves games, and answers console commands
and reads of the running game.

It plays the role of X-Ray's in-process `xrServer`; nothing here is networked. As its tier requires
([crate tiers](../../README.md#crate-tiers)), it depends on the simulation crates and the state, never on a window,
presentation, the tools, the control endpoint's wire or the game's root crate.

## Modules

| Module        | Holds                                                                                                 |
| ------------- | ----------------------------------------------------------------------------------------------------- |
| `console/`    | The server's console family, the line its commands receive, its effects and its commands.             |
| `flow/`       | `GameServer`, its notices and flow stage, and `GameSimulation` with its event log and A-Life history. |
| `host/`       | The mounted tree with its target engine, configs and materials, read once per run.                    |
| `level/`      | One level opened from the tree: its data, player start, weather and visual source.                    |
| `load/`       | Loads and their progress: an opening, a level change, a preload, a save restore.                      |
| `read/`       | Reads of the running game between two ticks, their reports, panel reads and the A-Life history.       |
| `save/`       | The run's saves, the save job and its thumbnail frame, save answers; the save file format in `file/`. |
| `session/`    | A session opened from a load request (`read/`), its recording and replay (`record/`), its levels.     |
| `validation/` | The tree's configs checked with no game, reported with the file and line of each issue.               |

An item is `pub` and exported from the crate root when presentation, `xrf-game-tools`, the root crate or a dependent
crate's tests name it; otherwise it is `pub(crate)`. A type that only appears in a public item's signature is `pub`
without the root export.

## Flow

`GameServer<P>` runs one game at a time, from opening to stop.

- **Loads.** Each opening, level change and preload runs as a `GameLoadTask` on the run's single load queue, over the
  `LoadWorkers` it is given. Level reads therefore share the pool's limit with the view's loads, and progress while the
  server is pumped. A load also reads the parts `P` (`GameLoadParts`) that a windowed run needs; a run with no view
  uses `()`.
- **Settling.** A load stays unsettled until both the server's part has finished and the view has released it, in
  either order.
- **Level changes** (`travel`). A level the world still holds changes seamlessly: the loop keeps playing while the level
  reads, and enters it at the next tick. During a replay, the loop waits at the tick that enters a level, and the pump
  reads that level through the same `GameTravel`, with or without a view. A level that fails to read faults the
  replay's loop, which ends the run.
- **Preloads** (`preload`). A windowed run can keep a second level loaded beside the one played. The preload reads under
  its own handle at lower priority, skips the simulated part, and ends with a `Preloaded` notice. A level change to a
  level still preloading joins that read (`GamePreload::join`), raises it to the shown level's priority, and enters it
  seamlessly once read.
- **Restores.** A save is installed in place when the game already plays the save's spawn and level; otherwise it opens
  as a new game from its spawn.
- **Stop.** Stopping joins the game's loop.
- **Notices.** The server reports to its owner through `GameServerNotice`, collected after each console line's effects
  and once per frame after the pump. `wait` blocks a windowless run until a notice arrives; the root's `verify` uses it
  to wait for the replay verdict (`Replayed`).

The running game is a `GameSimulation`: its loop, level, seed, recording, save context, gameplay log and
`GameAlifeHistory`, built from the loop's events. A windowed run takes it over to play. `GameLoadProgress` reports a
load by the simulation's stages; presentation's loading view shows them beside its own.

## Console and reads

`GameServerFamily` is the server's console family. Its commands receive a `GameServerLine` with:

- the running game (`GameServerGame`: loop, A-Life history, save context);
- the run's saves and the frame a save uses as its thumbnail;
- the run's level, whether a game is playing, and the game graph's level names;
- the logger's levels;
- the effects a line requests from the play cycle (`GameServerEffect`).

`GameServerCommands::create` builds the commands: play (start, stop, quit, travel, status, hooks), rules, saves, pace,
game time, state check, export of the values read from configs, log, A-Life, inventory, weapons, movement and patrols.
Presentation wraps them into its own console and applies their effects after a line runs.

A `GameRead` is a question the console, panels or bridge ask the running game: A-Life, objects, finds, inventories,
weapons, patrols, hooks, rules or the state archive. A panel polls one through `GamePanelRead`. Each read formats its
own console lines (`GameRead::describe`). `GameWeaponReport::format_fire_mode` formats a fire mode as the HUD shows it.

## Tree and levels

`GameHost` holds what a run reads once for every game and level:

- the mounted tree (`GameFileSystem::mount`);
- its configs (`GameConfigs`, the `ConfigSource` every system reads);
- its materials;
- the cache for data levels derive, including built collision (`derived_data`), so no run rebuilds it.

`GameLevel` opens one level through `xrf-level-source`, with its player start and weather, for as long as it is played.
Opening a level that is still held, for example by the world's scene of a preloaded or departed level, shares that
session and scene. `GameLevelRegistry` on the host finds it by name unless the tree has changed.

- `GameLevel::list_levels` lists the tree's levels.
- `GameLevel::create_visuals` builds the state's `GameLevelVisuals`, one source for skeletons and shells. It reads
  through the level's `LevelSpawnVisualsPart`, the same cache the level's drawn source uses.

`GameConfigsValidator::validate` checks a mounted tree's configs with no game or level open. It runs the state's
`GameConfigCheck`s, the readers a new game uses, and answers an `xrf-report` `Report` with each issue at the line that
writes the value.

`GameDefinitions` loads the tree's definition files ([xrf-game-definition](../xrf-game-definition/README.md)) for that
check and for a start alike. A start refuses on any failure in them, naming every one.

## Sessions

A load opens a session on the run's host in two calls:

1. `GameSpawnStart::of_spawn` over the spawn read by `GameFileSystem::read_spawn`.
2. `GameSessionOpening::open` with the request, host, spawn start and build, on a `GameSessionReadContext` (the read
   pool and the stage observer).

The opening reads the actor's `GameLevel` alongside `GameSessionRead::read`, then calls `GameSession::open` over both
with `GameSessionParts::of_level` (start camera, visual bodies and shells, and the build saves record). It returns the
session and the level to present (`GameLevelSession`).

- The recording opens first, so a recording that cannot be read or written stops the load before any simulation level
  file is read. The start then reads alongside the level's physics and AI map.
- A session read error is reported before a level error.
- Tests open a session over the same read with fixture parts.
- Later levels are read by `GameTravel` when the game or its replay enters them; `GameLevelLoader` reads their
  simulated part.

`GameRecorder` writes a session's commands, digests and loads. `GameReplay` reads them back, and `GameReplayCheck`
compares each `GameStateDigest`, ending in a `GameReplayVerdict`. The header names the state's fields, each digest
line holds their 32-bit values, and a mismatch names the fields that differ.

## Saves

`GameServerSaves` owns the run's saves: the store, the save job, listings, deletions, and the saves that loads read for
the pump to install or open. The job writes the running game off the loop thread, with a windowed run's frame as the
thumbnail (`GameSaveFrame`).

| Type                | Role                                                                        |
| ------------------- | --------------------------------------------------------------------------- |
| `GameSaved`         | Converts the state to its saved form and back (in `xrf-game-state`).        |
| `save/file/`        | Converts the saved form to a file and back.                                 |
| `GameSaveSnapshot`  | The copy taken between ticks; writes the header.                            |
| `GameSaveContext`   | The origin a session's saves record.                                        |
| `GameSaveCodec`     | Full save files, as recordings and round trips keep them.                   |
| `GameSaveLoad`      | Reads a body, checks its origin and proves its digest before installing it. |
| `GameSaveRoundTrip` | Saves and loads a replay's state in place (`--save-every`).                 |

`GameSaveLoad::apply` reads the body (`GameState::read_saved`), compares its origin, proves its digest (`GameSaveProof`)
and only then installs it, so a refused save leaves the running game unchanged.

## Fixtures

The `fixtures` feature serves dependent crates' tests. A normal build never enables it. It enables `xrf-game-state`'s
fixtures and the generated tree's crates.

- `fixtures::fixture_server`: a windowless test game with its loop and A-Life history. It provides the server's line
  and game to presentation's test wrappers, reads and waits for the loop's tick, pace and first frame, polls a reply
  until answered, and parses a command's built line back to its arguments.
- `fixtures::fixture_game_server`: a server on a generated tree playing that test game, adopted without reading a
  spawn, plus a wait for a load failure.
- `fixtures::fixture_saves`: a test session's save context, with an explicit test build.
- `fixtures::fixture_alife_history`: a history of four switches.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-server
```

| Tests                                                | Cover                                                                                                              |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| read tests                                           | Each read over a test game from `xrf-game-state`'s fixtures.                                                       |
| `tests/console/`                                     | Commands through the server's own registry, with no window.                                                        |
| `tests/session/`                                     | Sessions opened from a generated tree, recorded and replayed; a new game reaches the digest `xrf-game-state` pins. |
| `tests/game_configs.rs`, `tests/game_file_system.rs` | Reading the tree's configs and level files.                                                                        |
| `tests/game_save_load.rs`                            | Loading, proving and refusing a save body.                                                                         |
| `tests/game_save_round_trip.rs`                      | A save round trip.                                                                                                 |

Tests of how presentation wraps commands, forwards their lists or applies their effects live in presentation.
