# xrf-game-state

The game's simulation, composed: the state every system steps, the commands that change it, the tick's phases, a new
game's start, and the form a save holds of it. It reads no file and mounts no tree. It builds and runs with no window,
renderer, world, level presentation, audio, overlay or UI, so a test or another binary can step a game without
presentation. [xrf-game-server](../xrf-game-server/README.md) mounts the tree, opens games over it, records and replays
them, and writes and loads their save files.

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
- **Commands** come in two families, by what they do rather than who sends them. `GameControlCommand` tells the creature
  it names a `GameControl`: input and a heading to its `CreatureIntent`, the use key and the firearm's commands to its
  `CreatureRequests`, an `InventoryCommand` to its inventory; one for an id naming no object, or needing an intent the
  creature lacks, is refused with `GameError::Control`, changing nothing. `GameWorldCommand` changes the world past any
  controller: the player's pose and noclip, game time, a patrol, a level, a spawn, an attack order, an item given. A
  recording line holds either family; every type a line reaches refuses a field it does not know, so a line of another
  form is refused at its number.
- **The phases** (`phase/`, named by `GameSystem`) run each tick in order: intake, think, act, resolve, simulate, the
  scripts' update, perceive, publish. Systems hand each other what a tick did only through the tick's channels.
- **The use key** is resolved in the state, never by presentation: `GameControl::Use` joins the creature's requests
  (refused for a creature with no intent), and Act's first system, interact, takes the presses in id order, finding what
  each creature looks at from its own mover's eye among the holders it may search. An item is taken as
  `InventoryCommand::Take` takes it; a holder is told as `GameEvent::Search`, on which the game opens the player's
  search window; nothing looked at changes nothing. A recording keeps the use, not what it met.
- **Requests** (`GameStores::requests`) are what creatures are asked once. Interact, weapons and uses each take their
  own part, and a row left empty is removed, so a tick that took everything leaves no trace in the digest. One made
  after its system stepped, as a script's callback may, waits for the next tick, through a save too.
- **Creatures' decisions** are [xrf-game-behaviour](../xrf-game-behaviour/README.md)'s, which cannot reach `GameState`:
  think hands its attack controller the stores it reads and the `CreatureIntent` and `CreatureRequests` rows
  ([xrf-game-contract](../xrf-game-contract/README.md)) it writes, and the attack command gives the orders it follows.
- **Creatures' memories** (`GameStores::memories`) are the same crate's: perceive hands it the tick's hits, its sounds and
  the dead, after the scripts' update and before publish empties the channels.
- **Hits** (`hit/`) adapt the creature crates to the bullets' targets and the health visuals; **scripts** (`script/`)
  are the resolved hooks, callbacks and the object API a script sees.
- **Time** (`time/`) is the game's clock, run by the ticks and set by `GameTimeCommand`.
- **Saved form** (`state/game_saved.rs`): `GameSaved` is the parts of the state a save holds. `GameState::take_saved`
  copies them between ticks, `GameSaved::encode` writes them as a save's body, `GameState::read_saved` reads a body with
  the game's key tables and hitbox sets, and `GameState::load_saved` puts what was read in place. The save file around a
  body, its origin and the proof of its digest are the server's.
- **A new game's start** (`spawn/`): `GameSpawnStart` is a read spawn as a new game places it, and `GameStart::read`
  makes the start from it, a `ConfigSource`, the characters already read (`GameStartCharacters`), the engine and the
  seed (`GameStartParts`). `GameState::of_start` builds the state from that start and what its caller gives besides
  (`GameStateParts`): the player's mover, the level's physics, AI map (`GameLevelMap`) and visuals, how far sounds carry
  (`SoundRangeSource`), and the thread pool. Neither reads a tree, so the server hands in what it read of the tree and a
  test text configs and a spawn in memory. The crate reads no build identity and never reaches for a thread pool it was
  not given.
- **Runs** (`run/`): `GameState::start_loop` starts the loop over a state from its tick at the game's rate, as every
  run starts it.

An item is `pub` and exported at the crate root once another crate's code or test names it, and `pub(crate)` otherwise;
a type none names but a public item shows is `pub` alone. What a script defines and calls (`ScriptModule`,
`GameObjectApi`) is `pub` too, though only the crate's own tests call it.

## Dependencies

The crate names no crate that opens a tree, its configs or a level of it: not `xrf-vfs`, `xrf-ltx-project`,
`xrf-level-source` or `xrf-session`, which the game's tier test refuses. What it keeps of the tree's data is handed to
it read, and a visual or config it needs later it asks of the source given (`SkeletonSource`, `ShellSource`,
`SoundRangeSource`, `ConfigSource`). It never names a window, input, renderer, world, level presentation, audio,
overlay, UI, settings, console or developer tools crate: not `wgpu`, `naga`, `sdl3`, `egui`, `cpal`, `xrf-audio`,
`xrf-renderer*`, `xrf-world`, `xrf-level-presentation`, `xrf-game-platform`, `xrf-game-overlay`, `xrf-game-ui`,
`xrf-game-settings`, `xrf-game-console`, `xrf-game-devtools` or `xrf-game-endpoint`. Its thread pool comes through
`xrf-job`.

## Fixtures

The `fixtures` feature builds `fixtures`: test games on a field of stalkers (flying, walking, on a patrol, in a squad,
over a travel graph), an armed game for combat, configs from text, a new game's spawn in memory with the digest it opens
at, the walk the digest and recording tests step, the checks of digests, the loop started over a game, and the helpers
the game's tests share. Dependent crates' tests turn it on; nothing in a normal build does.

## Checks

Run `cargo test --locked -p xrf-game-state` from the repository root. Its tests pin the state's digest: a fixed
flight's digest (`src/tests/game_state_digest.rs`), a game started from text configs (`src/tests/game_start.rs`), the
walk's tripwires (`src/tests/game_walk_digest.rs`), the parts a save names (`src/tests/game_state_archive.rs`), and
saves loaded back in place (`src/tests/game_saved.rs`).
