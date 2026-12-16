# xrf-game-server

The simulation's side of the game with no window, as X-Ray's in-process `xrServer` is to its client: nothing here is
networked. Its flow, `GameServer<P>`, opens games on their own threads with the parts `P` (`GameLoadParts`) a run
showing the game reads beside each load, moves the game played between levels (`travel`, a replay's levels followed in
its pump), puts a save a load read in place of the game settled on its spawn and level, or opens it from its spawn,
holds each load unsettled until the server's part ended and its view released it, in either order, stops games joining
their loops, and tells its owner in notices (`GameServerNotice`) taken after each line's effects and once a frame after
its pump; `wait` blocks a run with no window until it has news, as the root's `verify` waits for the verdict of its
replay (`Replayed`). It runs the game's simulation (`GameSimulation`: its loop, level, seed, recording, save context and
the gameplay log and A-Life history kept from the loop's events, which the server hands on for a run that shows the game
to play), the server's console family (`GameServerFamily`, its line `GameServerLine`: the running game's loop and A-Life
history and the save context (`GameServerGame`), the run's saves with the frame a save takes as its thumbnail, the run's
level, whether a game is played and its game graph's levels as play tells them, the logger's levels and the effects its
lines ask of play, `GameServerEffect`) with the commands of play (start, stop, quit, travel, status, hooks), the rules,
saves, the loop's pace, game time, the state's check, the log, A-Life, inventories, weapons, movement and patrols, which
presentation wraps into its own console (`GameServerCommands::create`) and whose effects it applies once a line ran; the
run's saves (`GameServerSaves`: the store, the save job writing the running game off the loop's thread with the frame a
run showing it makes as its thumbnail (`GameSaveFrame`), listings and deletions, and the saves loads read, which the
server's pump puts in place or opens) and the answers of the save commands (`save/`); the reads of the running game the
console, the panels and the bridge ask (`GameRead`, the reads of A-Life, objects, finds, inventories, weapons, patrols,
hooks, the rules and the state's archive, and `GamePanelRead`); the A-Life history the simulation keeps from the events
it takes (`GameAlifeHistory`); and a load's progress by the simulation's stages (`GameLoadProgress`), which
presentation's loading view follows beside its own. It mounts the tree (`host/`) and opens its levels (`level/`). It
opens every game's session and records and replays it (`session/`). It names the simulation's crates and the state,
never a window, presentation, the tools, the control endpoint's wire or the game's root, as its tier says ([crate
tiers](../../README.md#how-it-fits-together)).

## Parts

| Module     | Holds                                                                                                      |
| ---------- | ---------------------------------------------------------------------------------------------------------- |
| `console/` | The server's console family and line, the running game and pace lent to it, its effects and its commands.  |
| `flow/`    | The server, its notices and flow stage, and the running game's simulation with its event log and history.  |
| `host/`    | The tree: mounted with its target engine, its configs and materials, read once for every game and level.   |
| `level/`   | A level opened from the tree: its data, start and weather, and the source its visuals are read through.    |
| `load/`    | A load's progress, hold, thread and parts: an opening, a level change, a save put in place (`restore/`).   |
| `read/`    | Reads of the running game asked between two ticks, their reports, the panels' read and the A-Life history. |
| `save/`    | The run's saves, the save job and its frame, the save answers; the save file itself (`file/`).             |
| `session/` | A game's session opened from a load's request (`read/`), its recording and replay (`record/`), its levels. |

Every item is `pub(crate)` unless presentation, `xrf-game-tools`, the root or the `fixtures` feature need it; those are
`pub` and re-exported at the crate root (`GameServer`, its notices, the game it opened and the level it entered, the
flow stage, the load's id and kind, the run's host, the tree with its configs and an opened level, `GameSimulation`,
`GameRead`, `GamePanelRead`, `GameAlifeHistory`, the console family, line and effects, the commands whose lines
presentation, the tools and the root build, the run's saves, the frame a save takes as its thumbnail and the save
answers, the load's request with its game and recording, a recording's header, replay and verdict, the load progress,
its stages and the stage state presentation times its own stages with, the stages and observer of the session's read,
and the reads and reports they name).
A read's console lines are its own (`GameRead::describe`); the weapon report names a fire mode as the HUD shows it
(`GameWeaponReport::format_fire_mode`).

## The tree and its levels

`GameHost` holds what a run reads once and keeps for every game and level: the mounted tree (`GameFileSystem::mount`),
its configs (`GameConfigs`, the `ConfigSource` every system reads by) and its materials. `GameLevel` opens one level of
that tree as `xrf-level-source` reads it, with its player start and weather, for as long as the level is played;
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
levels are read by `GameLevelLoader`, whether the game travels or a replay enters them.

`GameRecorder` writes a session's commands, digests and loads; `GameReplay` reads one back and `GameReplayCheck`
compares each `GameStateDigest`, ending in a `GameReplayVerdict`. The header names the state's fields, each digest line
keeps their 32-bit values, and a parting names the fields that moved.

## Save files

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
with an explicit test build. The feature turns on `xrf-game-state`'s fixtures, whose test game it runs, and the
generated tree's crates. Nothing in a normal build turns it on.

## Checks

Run `cargo test --locked -p xrf-game-server` from the repository root. Its tests run each read over a test game from
`xrf-game-state`'s fixtures, and its commands through its own registry over that game with no window (`tests/console/`).
Sessions are opened from a generated tree, recorded and replayed in `tests/session/`, a new game at the digest
`xrf-game-state` pins. The tree's configs and level files are read in `tests/game_configs.rs` and
`tests/game_file_system.rs`. A save's body is loaded, proved and refused in `tests/game_save_load.rs`, and a round trip
runs in `tests/game_save_round_trip.rs`. Tests of how presentation wraps them, forwards their supplied lists or applies
their effects stay in presentation.
