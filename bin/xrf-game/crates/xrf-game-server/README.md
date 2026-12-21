# xrf-game-server

The simulation's side of the game with no window, as X-Ray's in-process `xrServer` is to its client: nothing here is
networked. It mounts the tree, opens, runs, records, replays and saves games, and answers the console and the reads
about the game running. It names the simulation's crates and the state, never a window, presentation, the tools, the
control endpoint's wire or the game's root, as its tier says ([crate tiers](../../README.md#how-it-fits-together)).

## Parts

| Module     | Holds                                                                                                      |
| ---------- | ---------------------------------------------------------------------------------------------------------- |
| `console/` | The server's console family and line, the running game and pace lent to it, its effects and its commands.  |
| `flow/`    | The server, its notices and flow stage, and the running game's simulation with its event log and history.  |
| `host/`    | The tree: mounted with its target engine, its configs and materials, read once for every game and level.   |
| `level/`   | A level opened from the tree: its data, start and weather, and the source its visuals are read through.    |
| `load/`    | A load, its progress, task and parts: an opening, a level change, a preload, a save put in place.          |
| `read/`    | Reads of the running game asked between two ticks, their reports, the panels' read and the A-Life history. |
| `save/`    | The run's saves, the save job and its frame, the save answers; the save file itself (`file/`).             |
| `session/` | A game's session opened from a load's request (`read/`), its recording and replay (`record/`), its levels. |

An item is `pub` and exported at the crate root once presentation, `xrf-game-tools`, the root or a dependent crate's
test names it, and `pub(crate)` otherwise; a type none of them names but a public item shows is `pub` alone.

## The flow

`GameServer<P>` runs one game at a time, from its opening to its stop:

- It runs each opening, travel and preload as a load on the run's one queue (`GameLoadTask` over the `LoadWorkers` it is
  handed), so a level the game reads shares the pool's bound with the view's loads and goes on while the server is
  pumped. A load reads the parts `P` (`GameLoadParts`) a run showing the game reads beside it; a run with no view loads
  `()`.
- It holds a load unsettled until the server's part ended and its view released it, in either order.
- It moves the game played between levels (`travel`). A replay's loop waits at the tick that enters a level, and the
  pump reads that level by the same `GameTravel` and supplies it, with a view or without one; a level that does not read
  faults the replay's loop, which ends the run. A level the world still holds travels seamlessly: the loop plays on
  while it reads and enters it at its next tick.
- It preloads a level (`preload`) for a run showing the game to keep loaded beside the level played: read under a handle
  of its own behind the level played, its simulated part not read, and told `Preloaded`. A travel to a level still
  preloading joins that read (`GamePreload::join`), raised to a shown level's priority, and is entered seamlessly once
  read.
- It puts a save a load read in place of the game settled on the save's spawn and level, or opens it from its spawn.
- It stops a game by joining its loop.
- It tells its owner what happened in notices (`GameServerNotice`), taken after each line's effects and once a frame
  after its pump. `wait` blocks a run with no window until it has news, as the root's `verify` waits for its replay's
  verdict (`Replayed`).

The game it runs is a `GameSimulation`: its loop, level, seed, recording and save context, and the gameplay log and
A-Life history (`GameAlifeHistory`) kept from the loop's events, which the server hands on for a run that shows the game
to play. `GameLoadProgress` tells a load by the simulation's stages, and presentation's loading view follows it beside
its own.

## The console and the reads

`GameServerFamily` is the server's console family and `GameServerLine` what its commands are lent: the running game
(`GameServerGame`: its loop, A-Life history and save context), the run's saves with the frame a save takes as its
thumbnail, the run's level, whether a game is played and its game graph's levels as play tells them, the logger's
levels, and the effects a line asks of play (`GameServerEffect`).

Its commands (`GameServerCommands::create`) are those of play (start, stop, quit, travel, status, hooks), the rules,
saves, the loop's pace, game time, the state's check, the log, A-Life, inventories, weapons, movement and patrols.
Presentation wraps them into its own console and applies their effects once a line ran.

A `GameRead` is what the console, the panels and the bridge ask of the running game: A-Life, objects, finds,
inventories, weapons, patrols, hooks, the rules and the state's archive; a panel polls one through `GamePanelRead`. A
read's console lines are its own (`GameRead::describe`); the weapon report names a fire mode as the HUD shows it
(`GameWeaponReport::format_fire_mode`).

## The tree and its levels

`GameHost` holds what a run reads once and keeps for every game and level: the mounted tree (`GameFileSystem::mount`),
its configs (`GameConfigs`, the `ConfigSource` every system reads by), its materials, and the cache levels keep what
they derive in, their built collision among it (`derived_data`; none derives it anew each run). `GameLevel` opens one
level of that tree as `xrf-level-source` reads it, with its player start and weather, for as long as the level is
played. A level opened again while something still holds it, such as the world's scene of a level preloaded or left,
shares its session and so that scene; the host's `GameLevelRegistry` finds it by name unless the tree changed since.
`GameLevel::list_levels` names the tree's levels. `GameLevel::create_visuals` builds the state's `GameLevelVisuals`, one
source for skeletons and shells that reads through the level's `LevelSpawnVisualsPart`, the cache the level's drawn
source reads through too.

## Opening a session

A load opens a session in two calls, on the run's host: `GameSpawnStart::of_spawn` over the spawn it read
(`GameFileSystem::read_spawn`), then `GameSessionOpening::open` with the request, the host, the spawn's start and the
run's build, on a `GameSessionReadContext` (the pool it reads on and the observer of its stages). It reads the actor's
`GameLevel` beside `GameSessionRead::read` and opens `GameSession::open` over both with `GameSessionParts::of_level`
(the start camera, the visuals bodies and shells read through, and the build the saves name), answering the session and
the level the caller presents it by (`GameLevelSession`). The recording opens first, so one that does not read or write
stops the read before any of the simulation's level files is read; the start then reads beside the level's physics and
AI map. The read's error is told before the level's. Tests open a session over the same read with fixture parts. Later
levels are read by `GameTravel` when the game or its replay enters them, their simulated part by `GameLevelLoader`.

`GameRecorder` writes a session's commands, digests and loads; `GameReplay` reads one back and `GameReplayCheck`
compares each `GameStateDigest`, ending in a `GameReplayVerdict`. The header names the state's fields, each digest line
keeps their 32-bit values, and a parting names the fields that moved.

## Saves

`GameServerSaves` is the run's saves: the store, the save job, listings and deletions, and the saves loads read, which
the server's pump puts in place or opens. The job writes the running game off the loop's thread, with the frame a run
showing the game makes as the save's thumbnail (`GameSaveFrame`).

The state turns itself into a saved form and back (`GameSaved`); `save/file/` turns that form into a file and back.
`GameSaveSnapshot` is the copy taken between ticks and writes the header, `GameSaveContext` the origin a session's saves
name, `GameSaveCodec` the whole save files a recording and a round trip keep. `GameSaveLoad::apply` reads a body
(`GameState::read_saved`), compares its origin and proves its digest (`GameSaveProof`), and only then puts it in place,
so a body refused leaves the running game as it was. `GameSaveRoundTrip` saves and loads a replay's state in place
(`--save-every`).

## Fixtures

The `fixtures` feature serves a dependent crate's tests (`fixtures::fixture_server`): a test game run with no window,
its loop and A-Life history, which lends the server's line and the game to presentation's lends, with the loop's tick,
pace and first frame read and waited for; a reply polled until answered; and a command's built line read back to its
arguments. `fixtures::fixture_game_server` adds a server on a generated tree playing that test game, adopted with no
spawn read, and the wait for a load's failure. `fixtures::fixture_saves` is the save context of a test session, made
with an explicit test build, and `fixtures::fixture_alife_history` a history of four switches. The feature turns on
`xrf-game-state`'s fixtures, whose test game it runs, and the generated tree's crates. Nothing in a normal build turns
it on.

## Checks

Run `cargo test --locked -p xrf-game-server` from the repository root. Its tests run each read over a test game from
`xrf-game-state`'s fixtures, and its commands through its own registry over that game with no window (`tests/console/`).
Sessions are opened from a generated tree, recorded and replayed in `tests/session/`, a new game at the digest
`xrf-game-state` pins. The tree's configs and level files are read in `tests/game_configs.rs` and
`tests/game_file_system.rs`. A save's body is loaded, proved and refused in `tests/game_save_load.rs`, and a round trip
runs in `tests/game_save_round_trip.rs`. Tests of how presentation wraps them, forwards their supplied lists or applies
their effects stay in presentation.
