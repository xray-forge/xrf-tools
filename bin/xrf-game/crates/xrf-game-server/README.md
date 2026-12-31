# xrf-game-server

Runs games without a window: mounts the tree, opens, runs, records, replays and saves games, and answers console
commands and reads of the running game.

It has the role of X-Ray's in-process `xrServer`; nothing here is networked. Its
[crate tier](../../README.md#crate-tiers) allows the simulation crates and the state, but never a window, presentation,
the tools, the control endpoint's wire or the game's root crate.

An item is `pub` and exported from the crate root when presentation, `xrf-game-tools`, the root crate or a dependent
crate's tests name it; otherwise it is `pub(crate)`. A type that only appears in a public item's signature is `pub`
without the root export.

## Flow

`GameServer<P>` runs one game at a time, from opening to stop. The running game is a `GameSimulation`: its loop, level,
seed, recording, save context, gameplay log and the histories of its events.

- **Loads.** Each opening, level change and preload is a `GameLoadTask` on the run's single load queue, over the
  `LoadWorkers` it receives, so level reads share the pool's limit with the view's loads. A load also reads the parts
  `P` (`GameLoadParts`) of a windowed run; a run without a view uses `()`. `GameLoadProgress` reports its stages.
- **Settling.** A load stays unsettled until the server's part has finished and the view has released it, in either
  order.
- **Level changes** (`travel`). A level the world still holds changes seamlessly: the loop keeps running while the level
  reads, and enters it at the next tick. In a replay the loop waits at the tick that enters a level until the pump has
  read it. A level that fails to read faults the replay's loop, which ends the run.
- **Preloads** (`preload`). A windowed run can keep a second level loaded beside the current one. The preload reads at
  lower priority, takes the objects of the level's own but neither its physics nor its AI map, and ends with a
  `Preloaded` notice. A travel to a level still preloading joins that read, raises its priority, and enters the level
  seamlessly once read.
- **Restores.** A save is restored in place when the game already runs on the save's level; otherwise it opens as a new
  session on that level. One of a level the running game's world lacks is refused, and the game plays on.
- **Stop.** Stopping joins the game's loop.
- **Notices.** The server reports to its owner through `GameServerNotice`, collected after each console line's effects
  and once per frame after the pump. `wait` blocks a windowless run until a notice arrives, such as the replay verdict
  (`Replayed`).

## Scenarios

`GameScenarioRunner` plays `scenario` definitions on a tree. It reads them from the files and directories of its caller
(`GameScenarioFiles`), for the definitions of the tree, which refuses scenarios of its own. A warning there is an error,
as what a misspelt name leaves out would not be checked. It reads the tree's world once, and opens each game in it as a
load does, but steps it itself (`GameScenarioPlay`), with no loop thread: so it sees each refused action and every tick,
and runs as fast as the game steps. A level change needs the server, so a scenario stays on its first level.

The first play asks the expectations (`ScenarioCheck`) and keeps a save of tick 1 and digests every 100 ticks. The second
play starts from that save. At each of those ticks it compares the digests, saves and loads, and compares them again,
so a difference tells whether a step or a load made it. A `GameScenarioReport` has the verdict and everything that
failed.

## Console and reads

`GameServerFamily` is the server's console family, and `GameServerCommands::create` builds its commands. Each command
receives a `GameServerLine` with:

- the running game (`GameServerGame`: loop, event histories, save context);
- the run's saves and the frame a save uses as its thumbnail;
- the run's level, whether a game is running, and the game graph's level names;
- the logger's levels;
- the effects the line requests (`GameServerEffect`).

Presentation wraps the commands into its own console and applies their effects after a line runs.

A `GameRead` runs between two ticks and answers the console, a panel or the bridge. Each read formats its own console
lines (`GameRead::describe`), and a panel polls one through `GamePanelRead`.

## Tree and levels

`GameHost` holds what a run reads once for every game and level:

- the mounted tree (`GameFileSystem::mount`);
- its configs (`GameConfigs`, the `ConfigSource` every system reads);
- its materials;
- the cache of data derived from levels, including built collision (`derived_data`).

`GameLevel` opens one level through `xrf-level-source`, with its player start and weather. Opening a level that is still
held, for example by the scene of a preloaded or departed level, shares its session and scene, unless the tree has
changed.

- `GameLevel::list_levels` lists the tree's levels.
- `GameLevel::create_visuals` builds the state's `GameLevelVisuals`, one source for skeletons and shells. It shares its
  cache with the level's drawn source.

`GameConfigsValidator::validate` checks a mounted tree's configs without a game or an open level. It uses the readers of
a new game, lists the X-Ray sections that the definitions leave out, and returns an `xrf-report` `Report` with each
issue at the line of the value.

`GameDefinitions` loads the tree's definition files ([xrf-game-definition](../xrf-game-definition/README.md)) for that
check and for a game's start. A start refuses any failure in them, and names every one.

## Sessions

A `GameLoadRequest` asks for a new game by its `NewGameOptions`, for the game a recording names, or for a save. Once the
tree's definitions are read, `GameSessionRequest::resolve` settles it. A save starts as a new game of its seed and
player's entity, and its body then replaces the rest. The load opens the session on the run's host in two calls:

1. `GameWorldStart::place` creates the objects that the host's definitions place in the world, whose graph
   `GameFileSystem::read_world_graph` joins from the levels' files, with the contents of every level that
   `GameDefinitionFiles::read_levels` reads, and `set_actor` the player when the game chooses one.
2. `GameSessionOpening::open` with the settled request, host, world start and build, on a `GameSessionReadContext` (the
   read pool and the stage observer).

The opening returns the session and the level to present (`GameLevelSession`).

- The recording opens first, so one that cannot be read or written stops the session's read early. The new game's start
  and the AI map then read in parallel with the level and its physics. The navigation mesh is built from the AI map and
  kept in the level's cache, beside the physics.
- An error of the session's read is reported before an error of the level.
- `GameTravel` reads later levels when the game or its replay enters them, each with its own definitions.

`GameRecorder` writes a session's commands, digests and loads. `GameReplay` reads them back, and `GameReplayCheck`
compares each `GameStateDigest` and ends in a `GameReplayVerdict`. The header names the state's fields and each digest
line holds their 32-bit values, so a mismatch names the fields that differ.

## Saves

`GameServerSaves` owns the run's saves: the store, the save job, listings, deletions, and the saves read for the pump to
restore or open. The job writes the running game outside the loop's thread, with a windowed run's frame as the thumbnail
(`GameSaveFrame`).

| Type                | Role                                                                      |
| ------------------- | ------------------------------------------------------------------------- |
| `GameSaved`         | Saved form of the state (in `xrf-game-state`).                            |
| `GameSaveSnapshot`  | Copy taken between ticks; creates the header.                             |
| `GameSaveContext`   | Origin written in a session's saves.                                      |
| `GameSaveCodec`     | Whole save files in recordings and round trips.                           |
| `GameSaveLoad`      | Reads a body, compares its origin and proves its digest before restoring. |
| `GameSaveRoundTrip` | Saves a replay's state and loads it back in place (`--save-every`).       |

A save that `GameSaveLoad::apply` refuses for its body, digest or level leaves the running game unchanged.

## Fixtures

The `fixtures` feature serves the tests of dependent crates, and a normal build never enables it. It also enables the
fixtures of `xrf-game-state` and the crates that generate a tree.

- `fixtures::fixture_server`: a windowless test game with its loop and event histories, waits for the loop's tick, pace
  and first frame, and helpers for replies and command lines.
- `fixtures::fixture_game_server`: a server on a generated tree running that test game without reading a world, and a
  wait for a load failure.
- `fixtures::fixture_saves`: a test session's save context, with a test build.
- `fixtures::fixture_alife_history`: a history of four switches, alone and as a game's histories.
- `fixtures::fixture_damage_history`: a history of three hits on two creatures.
- `fixtures::fixture_effect_history`: a history of four changes of effects on two creatures.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-server
```

`src/tests/console` runs commands through the server's own registry, and `src/tests/session` opens, records and replays
sessions from a generated tree. A new game must reach the digest that `xrf-game-state` pins. Presentation tests how it
wraps the commands and applies their effects.
