# xrf-game-state

The composed game simulation: the state every system steps, the commands that change it, the tick's phases, a new
game's start, and the state's saved form.

It reads no files and mounts no tree. It builds and runs without a window, renderer, world, level presentation, audio,
overlay or UI, so tests and other binaries can step a game without presentation.
[xrf-game-server](../xrf-game-server/README.md) mounts the tree, opens games, records and replays them, and writes and
loads save files.

## State and frames

`GameState` is the loop state: the world (objects, stores, random streams), game progress, static data read once, the
level played, the tick's channels and the script hooks. `GameCommand` is every change to it. `GameFrame` is what a tick
publishes for presentation: everything that moves each tick, including the motion of the firearm in hand
(`GameHandFrame`).

The played level lives in `state/level/`:

- `GameLevelState` is the level as it is stepped.
- `GameLevelVisuals` reads creature skeletons and prop shells.
- `GameLevelEntry` carries both to the loop on a level change.

## Digests

`GameStateDigest` (`state/digest/`) is the state hashed at a tick. A load proves itself against it, and a replay is
checked against it. `GameStateDigests` computes it together with per-field digests to depth 3 (`tick`,
`world.stores.intents`) in one walk.

## Commands

Commands come in two families, split by effect rather than sender.

- `GameControlCommand` gives the named creature a `GameControl`. Input and heading go to its `CreatureIntent`, the use
  key and firearm commands to its `CreatureRequests`, and an `InventoryCommand` to its inventory. A command naming no
  object, or needing an intent the creature lacks, fails with `GameError::Control` and changes nothing.
- `GameWorldCommand` changes the world directly: the player's pose and noclip, game time, a patrol, a level, a spawn,
  an attack order, a given item.

A recording line holds either family. Every type a line reaches rejects unknown fields, so a line in another format is
refused with its line number.

## Tick phases

The phases (`phase/`, named by `GameSystem`) run each tick in this order: intake, think, act, resolve, simulate, script
update, perceive, publish. Systems pass results to each other only through the tick's channels.

- **Use key.** The state resolves it, never presentation. `GameControl::Use` adds to the creature's requests and is
  refused for a creature without an intent. Interact, the first act system, takes the presses in id order and finds
  what each creature looks at from its body's eye, among holders it may search. An item is taken as
  `InventoryCommand::Take` would take it. A holder raises `GameEvent::Search`, which opens the player's search window.
  Looking at nothing changes nothing. A recording keeps the press, not its target.
- **Requests** (`GameStores::requests`) are one-shot asks of a creature. Interact, weapons and uses each take their own
  part, and empty rows are removed, so a tick that consumed every request leaves no trace in the digest. A request made
  after its system ran, for example by a script callback, waits for the next tick, across a save as well.
- **Decisions** belong to [xrf-game-behaviour](../xrf-game-behaviour/README.md) and
  [xrf-game-navigation](../xrf-game-navigation/README.md), which cannot reach `GameState`. Think steps patrols and
  formations, gathers where everyone stands, steps those making way and attacks, each on its own rows, then writes each
  creature's `CreatureIntent`
  ([xrf-game-contract](../xrf-game-contract/README.md)) whole while nobody moves. The attack command issues the orders
  attacks follow.
- **One move a creature.** `think_phase.rs` picks what moves it, a hit it reacts to before one it makes way for, its
  formation slot and its patrol, and apart from that what it turns to, its aim before its striker before its way. A
  death ends its sources, its path, its attack order and its intent.
- **One movement pass.** Act moves every mover in id order, the player in the physics world and the rest on the AI map.
  A creature gets its mover as it comes online and loses it offline.
- **Memories** (`GameStores::memories`) belong to the same crate. Perceive passes it the tick's hits, sounds and deaths,
  after the script update and before publish clears the channels.
- **Knockback** runs after health in resolve. It launches those the tick's hits left alive or knocks them down, and has
  the dead fall. A blast waits in the state's stores until the next resolve sets it off.
- **Falls** step last in act, across the state's pool. `body/` stands between movement, which knows parts, and bodies,
  which know bones: `GameKnockdownBodies` answers movement's questions, `CreaturePoser` poses a creature by its motion,
  and `FallenPoses` keeps the bones of those off their feet, the same allocation for as long as one lies. Bullets,
  blasts and the frame all read these bones.
- **Staggers** step after knockback. One off its feet or staggering is asked for no move, no shot and no use.
- **Hits** (`hit/`) adapt the creature crates to bullet targets and health visuals.
- **Scripts** (`script/`) hold the resolved hooks, callbacks and the object API scripts see.
- **Time** (`time/`) is the game clock, advanced by ticks and set by `GameTimeCommand`.

## Models

Beside the frame, presentation subscribes to models (`GameLoop::subscribe`). Each is a `LoopModelRead`:

| Model                                   | Content                                                                   |
| --------------------------------------- | ------------------------------------------------------------------------- |
| `GameWeaponModelRead`                   | Rounds, ammo, fire mode.                                                  |
| `GameConditionModelRead`                | The player's condition.                                                   |
| `GameInventoryModelRead { owner }`      | An inventory.                                                             |
| `GameSearchModelRead { owner, holder }` | A search; runs the search rule each tick and yields `None` once it fails. |

A `GameModelKey` names a model's inputs, and a model is rebuilt only when its key moves. Key parts are:

- registry table stamps;
- values read directly where their row changes far more often than they do: the holder's aim as the player turns,
  satiety each tick, any creature's position;
- store row ticks, with `is_fresh` so a write in the same tick as the last build is not missed.

`tests/game_models.rs` steps a fight and a search tick by tick and asserts that an unchanged key builds an equal model.
`tests/game_unchanged_writes.rs` steps an idle armed game and lists every store row and registry table stamped without a
value change, so keys move only on real changes.

## Saved form

`GameSaved` (`state/game_saved.rs`) is the part of the state a save holds.

- `GameState::take_saved` copies it between ticks.
- `GameSaved::encode` writes it as a save body.
- `GameState::read_saved` reads a body using the game's key tables and body models.
- `GameState::load_saved` installs what was read.

The server owns the save file around the body, its origin and the digest proof.

## New game start

- `GameSpawnStart` (`spawn/`) is a read spawn as a new game places it.
- `GameStart::read` builds the start from it, a `ConfigSource`, pre-read characters (`GameStartCharacters`), the engine
  and the seed (`GameStartParts`).
- `GameState::of_start` builds the state from the start plus `GameStateParts`: the player's camera and mode, the level's
  physics, AI map (`GameLevelMap`) and visuals, sound ranges (`SoundRangeSource`), and the thread pool.

Neither reads a tree: the server passes in what it read, and tests pass text configs and an in-memory spawn. The crate
reads no build identity and uses only the thread pool it is given.

`GameState::start_loop` (`run/`) starts the loop from the state's tick at the game's rate; every run starts this way.

## Visibility

An item is `pub` and exported from the crate root when another crate's code or tests name it; otherwise it is
`pub(crate)`. A type that only appears in a public item's signature is `pub` without the root export. Script-facing
items (`ScriptModule`, `GameObjectApi`) are `pub` even though only this crate's tests call them.

## Dependencies

The crate depends on no crate that opens a tree, its configs or its levels: not `xrf-vfs`, `xrf-ltx-project`,
`xrf-level-source` or `xrf-session`; the game's tier test enforces this. Tree data arrives already read. Visuals and
configs needed later come from the sources it is given (`SkeletonSource`, `ShellSource`, `SoundRangeSource`,
`ConfigSource`).

It also depends on no window, input, renderer, world, level presentation, audio, overlay, UI, settings, console or
developer tools crate: not `wgpu`, `naga`, `sdl3`, `egui`, `cpal`, `xrf-audio`, `xrf-renderer*`, `xrf-world`,
`xrf-level-presentation`, `xrf-game-platform`, `xrf-game-overlay`, `xrf-game-ui`, `xrf-game-settings`,
`xrf-game-console`, `xrf-game-devtools` or `xrf-game-endpoint`. Its thread pool comes through `xrf-job`.

## Fixtures

The `fixtures` feature builds the `fixtures` module for dependent crates' tests; a normal build never enables it. It
provides:

- test games on a field of stalkers: flying, walking, on a patrol, in a squad, over a travel graph;
- an armed game for combat;
- configs from text;
- a new game's spawn in memory, with the digest it opens at;
- the walk the digest and recording tests step;
- digest checks, a loop started over a game, and shared test helpers.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-state
```

The tests pin the state's digest:

| Test                              | Pins                              |
| --------------------------------- | --------------------------------- |
| `src/tests/game_state_digest.rs`  | A fixed flight's digest.          |
| `src/tests/game_start.rs`         | A game started from text configs. |
| `src/tests/game_walk_digest.rs`   | The walk's tripwires.             |
| `src/tests/game_state_archive.rs` | The parts a save records.         |
| `src/tests/game_saved.rs`         | Saves loaded back in place.       |
