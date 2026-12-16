# xrf-game-state

The game's simulation, composed: the state every system steps, the commands that change it, the tick's phases, a new
game's start, the save codec, and the tree and level a game is read from. It builds and runs with no window, renderer,
world, level presentation, audio, overlay or UI, so a test or another binary can step a game without presentation.
[xrf-game-server](../xrf-game-server/README.md) opens games over it, records them and replays them.

## Parts

- **`GameState`** is the loop state: the world (objects, stores, random streams), the game's progress, the static data
  read once, the level played, the tick's channels, and the script hooks. `GameCommand` is everything that changes it,
  and `GameFrame` what a tick publishes for presentation to draw: what moves every tick, the firearm in hand's motion
  (`GameHandFrame`) among it.
- **Digests** (`state/digest/`): `GameStateDigest` is the state hashed at a tick, which a save's load is proved by and a
  replay is checked against; `GameStateDigests` takes it and the state's fields to depth 3 (`tick`,
  `world.stores.intents`) in one walk.
- **The level held** (`state/level/`): `GameLevelState` is the played level as it is stepped, `GameLevelVisuals` the
  sources its bodies' skeletons and props' shells are read through, and `GameLevelEntry` the two handed to the loop
  together on a level change.
- **Models** (`model/`) are what presentation subscribes to beside the frame (`GameLoop::subscribe`), each a
  `LoopModelRead`: `GameWeaponModelRead` (rounds, ammo, fire mode), `GameConditionModelRead`,
  `GameInventoryModelRead { owner }` and `GameSearchModelRead { owner, holder }`, which runs the search rule each tick
  and builds `None` once it refuses. A `GameModelKey` names what a model is built from: registry table stamps, values
  read straight where their row changes far more often than they do (the holder's aim as the player turns, satiety
  each tick, any creature's place), and store row ticks, with `is_fresh` so a write sharing the last build's tick is
  not missed. `tests/game_models.rs` steps a fight and a search tick by tick, holding that an unmoved key builds an
  equal model. A key moves only on a real change: `tests/game_unchanged_writes.rs` steps an idle armed game and names
  every store row and registry table a tick stamped with its value unchanged.
- **Commands** come in two families, by what they do rather than who sends them. `GameControlCommand` tells the
  creature it names a `GameControl`: input, a heading, the firearm's asks and the use key to its `CreatureIntent`, an
  `InventoryCommand` to its inventory; one for an id naming no object, or needing an intent the creature lacks, is
  refused with `GameError::Control`, changing nothing. `GameWorldCommand` changes the world past any controller: the
  player's pose and noclip, game time, a patrol, a level, a spawn, an attack order, an item given. A recording line
  holds either family; every type a line reaches refuses a field it does not know, so a line of another form is refused
  at its number.
- **The phases** (`phase/`, named by `GameSystem`) run each tick in order: intake, think, act, resolve, simulate, the
  scripts' update, publish. Systems hand each other what a tick did only through the tick's channels.
- **The use key** is resolved in the state, never by presentation: `GameControl::Use` is asked in
  `GameState::use_asks` (refused for a creature with no intent), and Act's first system, interact, takes the asks in
  order, finding what each creature looks at from its own mover's eye among the holders it may search. An item is taken as `InventoryCommand::Take` takes it; a holder is told as `GameEvent::Search`, on which the
  game opens the player's search window; nothing looked at changes nothing. A recording keeps the use, not what it met.
- **Creatures** (`creature/`) are the attack orders and the attack controller, which writes them into the creatures'
  `CreatureIntent` rows ([xrf-game-contract](../xrf-game-contract/README.md)); **hits** (`hit/`) adapt the creature
  crates to the bullets' targets and the health visuals; **scripts** (`script/`) are the resolved hooks, callbacks and
  the object API a script sees.
- **Time** (`time/`) is the game's clock, run by the ticks and set by `GameTimeCommand`.
- **Saves** (`save/`): `GameSaveContext` is the origin a session's saves name, `GameSaveSnapshot` the copy taken
  between ticks, `GameSaveLoad` the load that proves its digest (`GameSaveProof`), `GameSaveCodec` the whole save files
  a recording keeps, and `GameSaveRoundTrip` the saves and loads of a replay's state in place.
- **The tree** (`host/`): `GameHost` holds the tree (`GameFileSystem::mount`), its configs and materials.
- **A new game's start** (`spawn/`): `GameSpawnStart` is a read spawn as a new game places it, and `GameStart::read`
  makes the start from it, a `ConfigSource`, the characters already read, the engine and the seed (`GameStartParts`).
  `GameState::of_start` builds the state from that start and what its caller gives besides (`GameStateParts`): the
  player's mover, the level's physics, AI map (`GameLevelMap`) and visuals, and the thread pool. Neither reads a tree,
  so a test starts a game from text configs and a spawn in memory. The crate reads no build identity of its own
  (`GameSaveContext::new` takes it) and never reaches for a thread pool it was not given.
- **The opened level** (`level/`): `GameLevel` opens a level of the tree as `xrf-level-source` reads it, with its
  player start and weather; `GameLevel::list_levels` names the tree's levels. `GameLevel::create_visuals` builds its
  `GameLevelVisuals`, one source for skeletons and shells that reads through the level's `LevelSpawnVisualsPart`, the
  cache the level's drawn source reads through too.
- **Runs** (`run/`): `GameState::start_loop` starts the loop over a state from its tick at the game's rate, as every
  run starts it.

## Dependencies

The crate reads a level's data through `xrf-level-source` and its session parts through `xrf-session`. It never names
a window, input, renderer, world, level presentation, audio, overlay, UI, settings, console or developer tools crate:
not `wgpu`, `naga`, `sdl3`, `egui`, `cpal`, `xrf-audio`, `xrf-renderer*`, `xrf-world`, `xrf-level-presentation`,
`xrf-game-platform`, `xrf-game-overlay`, `xrf-game-ui`, `xrf-game-settings`, `xrf-game-console`, `xrf-game-devtools`
or `xrf-game-endpoint`. Its thread pool comes through `xrf-job`.

## Fixtures

The `fixtures` feature builds `fixtures`: test games on a field of stalkers (flying, walking, on a patrol, in a squad,
over a travel graph), an armed game for combat, configs from text, a new game's spawn in memory with the digest it opens
at, the walk the digest and recording tests step, the checks of digests, the loop started over a game, the save context
of a test session with an explicit test build, and the helpers the game's tests share. Dependent crates' tests turn it
on; nothing in a normal build does.

## Checks

Run `cargo test --locked -p xrf-game-state` from the repository root. Its tests pin the state's digest: a fixed
flight's digest (`src/tests/game_state_digest.rs`), a game started from text configs (`src/tests/game_start.rs`), the
walk's tripwires (`src/tests/game_walk_digest.rs`), the parts a save names (`src/tests/game_state_archive.rs`), and
saves loaded back in place (`src/tests/game_saved.rs`, `src/tests/game_save_round_trip.rs`).
