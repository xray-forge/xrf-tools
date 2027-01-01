# xrf-game-state

The composed game simulation: the state every system steps, the commands that change it, the tick's phases, a new game's
start, and the state's saved form.

It reads no files and mounts no tree. It runs without a window, renderer, world, level presentation, audio, overlay or
UI, so tests and other binaries can step a game alone. [xrf-game-server](../xrf-game-server/README.md) mounts the tree,
opens, records and replays games, and writes and loads save files.

## State and frames

`GameState` is the loop state: the world (objects, stores, random streams), game progress, static data read once, the
played level, the tick's channels and the script hooks. Every change to it is a `GameCommand`. `GameFrame` is what a
tick publishes for presentation: everything that moves each tick, including the motion of the firearm in hand
(`GameHandFrame`).

The played level is in `state/level/`:

- `GameLevelState` is the level as it is stepped.
- `GameLevelVisuals` reads creature skeletons and prop shells.
- `GameLevelEntry` carries both to the loop on a level change.

## Digests

`GameStateDigest` (`state/digest/`) is the hash of the state at a tick, which verifies loads and replays.
`GameStateDigests` computes it in one walk together with a digest per field, to depth 3 (`tick`,
`world.stores.intents`).

## Commands

A `GameCommand` names its sender (`GameCommandSource`: the player, a console, a script, the tools or the server) and
what it asks for (`GameCommandKind`). Recordings keep the sender, and no command applies differently by it.

The kinds have two families, split by effect rather than sender.

- `GameControlCommand` gives the named creature a `GameControl`. Input and heading go to its `CreatureIntent`, the use
  key and firearm commands to its `CreatureRequests`, and an `InventoryCommand` to its inventory. A command that names
  no object, or needs an intent the creature lacks, fails with `GameError::Control` and changes nothing.
- `GameWorldCommand` changes the world directly: the player's pose and noclip, game time, the level, a difficulty. Every
  other change is an action, which `RunAction` runs ([xrf-game-script](../xrf-game-script/README.md)).

A recording line holds either family. Every type in a line rejects unknown fields, so a line in another format is
refused with its line number.

## Damage types

A damage type (`damage/`) is a definition of what a hit does to a creature and what weakens it: how armour answers it,
what it takes or adds to, whether it opens a wound, and how it pushes. The state declares the kind, with the rule of
armour from health and the push from movement, so neither system names the other.

`DamageTypeDefinitions` gives each type an id by its `order`, then by its name, and health its table of rules
(`get_rules`). It adds two attributes a type to the game's registry, which effects and gear then change:
`immunity_<type>`, a factor on its hits, and `protection_<type>`, an amount taken off them.

`derives_from` makes a type a sort of another:

```ini
[damage_type.frost]
order = 15
derives_from = burn
armor = flat
armor_share = 0.1
push.rule = none
```

Immunities, protection and wear that a table gives for `burn` then hold for frost where the table does not name it, and
modifiers of `burn` change it too ([xrf-game-health](../xrf-game-health/README.md#damage-types)). The fields of the
type itself are never taken from the other. A type cannot derive from one that derives from another, so a value is found
in two looks.

What deals damage names its type: the round of a bullet, the blast and the fragments of an explosion, a strike with a
weapon or a body, and the body of a creature for its own hard landings. The state makes the hits of bullets, fragments
and landings, looking up the round, the explosion or the body at the hit, and those of strikes with weapons, on the
bodies that they reach.

## Time to kill

`TimeToKillTable::read` weighs the shots and seconds that guns take to kill from `GameDefinitions` alone, for the
[verb](../../README.md#time-to-kill) of that name. It puts a creature of the target's entity in an `ObjectRegistry` of
its own (`TimeToKillCreature`), has the inventory dress it, takes the shot from `ShotValues` and the harm from
`Health::preview`. So a new stage of a hit, or a new factor of a shot, is in the table without a change there.

## Input actions

A key does an action by its name. The game has its own actions, such as `jump` and `wpn_fire`, and its definitions
declare those that take the item of a slot in hand:

```ini
[input_action.wpn_2]
slots = sidearm

[input_action.draw_tool]
slots = detector, binoculars
```

- Each press takes the item of the next of `slots` that holds one, after the slot in hand, and puts it away when no
  other does.
- The first keys are those that `configs\default_controls.ltx` gives the name (`bind draw_tool kT`). Without them the
  action has no key until the player binds one.
- Its name is of lowercase letters, digits and underscores and starts with a letter, as the settings file holds it.
- An action of another name, or one that names no slot, a slot twice or one that is not drawn, stops the start. One with
  the name of an action of the game's own is left out, as the log says.

## Difficulties

A difficulty (`difficulty/`) is a definition with named presets of values. No difficulty, preset or name of one stands
in code. `DifficultyValues` declares every value that a preset may set, each read by one system: the state hands
`damage_dealt` to the weapons, `death_loot` to the death, and the rest to health, as the overrides of the player.

- `GameRules::difficulties` is what a game plays: for each difficulty a `DifficultyChoice`, the name of a preset with
  the values set by hand over it. It is saved, digested and named in a recording's header.
- `GameState::difficulty` holds the values joined of every choice. They are derived, so they are never saved: a start, a
  load and a `DifficultyCommand` join them again, before anything else changes.
- A preset keeps its written fields (`DefinitionFields`), and the join reads them with the values set by hand under the
  one schema. A value by hand is therefore held to the bounds and names of a definition.

## Tick phases

Each tick runs the phases (`phase/`, named by `GameSystem`) in this order: intake, think, act, resolve, simulate, script
update, logic, perceive, publish. Systems pass results to each other only through the tick's channels.

- **Requests** (`GameStores::requests`) are one-time actions for a creature. Each system that acts on them takes its
  own part, and empty rows are removed, so consumed requests leave no trace in the digest. A request made after its
  system ran, for example by a script callback, waits for the next tick, across a save as well.
- **Think** writes each creature's `CreatureIntent` ([xrf-game-contract](../xrf-game-contract/README.md)) whole while
  nobody moves. It steps patrols, formations, making way and attacks, each on its own rows. Their rules are in
  [xrf-game-behaviour](../xrf-game-behaviour/README.md) and [xrf-game-navigation](../xrf-game-navigation/README.md),
  which cannot reach `GameState`. The attack command gives the orders attacks follow.
- **One source moves a creature.** `think_phase.rs` picks a reaction to a hit first, then making way, the formation slot
  and the patrol. Separately it picks what the creature turns to: its aim, then its striker, then its path. Death ends
  its sources, path, attack order and intent.
- **Use key.** The state resolves it, never presentation. `GameControl::Use` adds a request, and Interact, the first act
  system, finds what each creature looks at from its body's eye. An item is taken as by `InventoryCommand::Take`; a
  holder it may search raises `GameEvent::Search`, which opens the player's search window; looking at nothing changes
  nothing. A bag on the ground is an item, so it is taken. A recording keeps the press, not its target.
- **Movement** is one pass in id order, with the player in the physics world and the rest on the navigation mesh. A
  creature has a mover only while online, and is put on the ground beside it as it gets one.
- **Falls** step in act, across the state's pool. Movement knows body parts and bodies know bones; `body/` connects
  them. `GameKnockdownBodies` serves movement, `CreaturePoser` poses a creature by its motion, and `FallenPoses` keeps
  the bones of fallen creatures, in one allocation while a body lies. Bullets, blasts and the frame read these bones.
- **Hits** (`hit/`) adapt the creature crates to bullet targets and worn armour.
- **Knockback** runs after health in resolve. It launches or knocks down creatures the hits left alive, and drops the
  dead. A queued explosion goes off at the next resolve.
- **Projectiles** fly in resolve, before explosions and bullets, and those that weapons launched this tick are made
  first. Each is an object of its level, always online there and released with it, so it has an id, is drawn and is
  saved. Nobody takes one, stands on it or is stopped by it. A blast finds those that it may set off among its targets.
- **Loose items** fall in act, between the obstacles and the falls of creatures. An item starts to fall when a transfer
  leaves it with no holder, whoever dropped it, so a script's drop falls too.
- **Staggers** step after knockback. A fallen or staggering creature does not move, shoot or use.
- **Memories** (`GameStores::memories`) belong to `xrf-game-behaviour`. Perceive passes it the tick's hits, sounds and
  deaths, after the script update and the world's rules, before publish clears the channels.
- **Scripts** (`script/`): the state joins every hook in `ResolvedHooks` and lends
  [xrf-game-script](../xrf-game-script/README.md) its parts of the world at each point that runs scripts.
- **Logic** runs the tree's `rule` definitions after the binders, on the tick's deaths, the changed facts and the time.
  The progress saves which rules have run; `rule_trace` keeps the latest firings for tools.
- **Time** (`time/`) is the game clock, advanced by ticks and set by `GameTimeCommand`.

## Models

Beside the frame, presentation subscribes to models (`GameLoop::subscribe`). Each is a `LoopModelRead`:

| Model                                   | Content                                                                   |
| --------------------------------------- | ------------------------------------------------------------------------- |
| `GameWeaponModelRead`                   | Rounds, ammo, fire mode.                                                  |
| `GameConditionModelRead`                | The player's condition.                                                   |
| `GameInventoryModelRead { owner }`      | An inventory.                                                             |
| `GameSearchModelRead { owner, holder }` | A search; runs the search rule each tick and yields `None` once it fails. |

A `GameModelKey` names a model's inputs, and a model is rebuilt only when its key moves. A key contains:

- registry table stamps;
- values read directly where their row changes far more often than they do, such as the holder's aim, satiety and a
  creature's position, or where they change as time passes and their row does not, as the time an effect has left;
- store row ticks. A whole step stamps one tick and keys are found between steps, so each write moves the key.

`tests/game_models.rs` asserts through a fight and a search that an unchanged key builds an equal model.
`tests/game_unchanged_writes.rs` lists every row and table an idle tick stamps without a value change.

## Saved form

`GameSaved` (`state/game_saved.rs`) is the part of the state a save holds.

- `GameState::take_saved` copies it between ticks.
- `GameSaved::encode` writes it as a save body.
- `GameState::read_saved` reads a body with the game's key tables and body models.
- `GameState::load_saved` puts what was read in place.

The server owns the save file around the body, its origin and the digest check.

## New game start

- `NewGameOptions` (`spawn/new_game/`) is what the one who starts a game chooses of it, each field optional. The menu,
  the console's `start`, the command line and code all fill this one type.
- `NewGameDefinitions::resolve` fills the rest from a `new_game` definition, the one named `default` unless the options
  name another, and gives a `NewGame` with everything settled. A recording keeps that whole, so a replay does not ask
  the definitions.
- `LevelDefinitions` (`spawn/level/`) holds the `level` definitions: where each level lies in the space that all share,
  and its links to others. `create_graph` joins the levels' own graphs into the world's, in the order of their names,
  and each link to the vertices nearest to its two ends. So a level's file names no other level.
- `LevelContents` (`spawn/level/`) is what definitions read with a level put there: its patrols, and the objects that
  exist only while it is played, with their ladders and volumes. `GameLevelState` holds that of the played level alone.
  The files of a level hold only definitions of that level, of the kinds that `LevelContents` reads. They may name the
  entities of the whole game, so `LevelContents::read` takes its `GameDefinitions`.
- An object of one level is a row of the registry as any other, with `ObjectRecord::is_level_scoped` set.
  `GameWorldStart::place` makes those of the opened level after the objects of the whole world. Entering a level
  releases those of the level left and makes its own, so a save holds those of the played level alone. A ladder is
  always one. A prop, a lamp, a cover or a volume is either one or an object of the whole world, as its file says. What
  offline life needs is never one: an item, a creature, a box of items, a smart terrain.
- `PlacementLights` (`spawn/placement/`) holds the lights that placed objects give, by the key of the object:
  `LevelContents` those of the played level's objects, the static data those of the whole world's.
  `GameState::find_light` puts an online object's light on its `GamePose`. Nothing of it is saved.
- `GameWorldStart` (`spawn/`) is the world of a new game: its graph, what each level contains, as start squads stand on
  patrols of all of them, the objects placed there and the level it opens on: the player's, or that of the save which
  then replaces the objects. `set_actor` makes the player a creature of another entity, which the player's movement,
  condition and accuracy are then read from.
- `PlacementDefinitions` (`spawn/placement/`) holds the `placement` definitions, which place every object of the whole
  world in a new game: the player's actor, creatures, items, boxes of items, props, volumes and smart terrains.
  `GameDefinitions::place` creates the `GamePlacements` of a graph from them, the objects numbered by key, and leaves
  out those on a level the graph lacks, with a line for the level. An object stands on the graph vertex nearest to its
  position, which a file never names. Two placements of one story id are refused, and so are two smart terrains of one
  name on two levels, since squads find one by its name alone.
- `GamePlacements::create_objects` makes the objects. Each starts as its entity says, as one made in play does: its
  switching, schedule and box, the rows of its item's definition, and for a creature those of its section in
  `system.ltx`. Its placement then changes what it chooses: its switching, visual, `ItemPart` or `CharacterPart`. A
  creature without a section refuses the game, and so does a tree that places no actor, or two.
- `GameEntities` (`spawn/entity/`) holds the `entity` definitions: the item, creature, weapon, ammo and armour that an
  object of it is, its inventory and loadout, whether it is solid or a smart terrain, how A-Life treats it, its custom
  data file and its story id. An object made in play is filled from it by the end of its step. Each part is declared by
  the crate that reads it, and only the definition itself is declared here.
- An object without a story id of its own takes the one its entity gives: in `[story_object]` of the entity's custom
  data file, else its `story_id`. A new game's objects are named at its start, and those created in play by the end of
  their step. Of two objects with one story id the first keeps it, and the other is logged.
- `FactionAssignment` (`spawn/`) gives each new person and squad its faction: the one of its placement, else of its
  character, else of its entity. A character's faction that nothing declares is logged, and gives none. The player has
  the faction of the actor that the new game chooses, not of the one placed.
- `GameStart::read` builds the start from it, a `ConfigSource`, pre-read characters (`GameStartCharacters`), the engine
  and the seed (`GameStartParts`).
- `GameState::of_start` builds the state from the start and `GameStateParts`: the player's movement mode, the
  level's physics, navigation mesh (`GameLevelMap`) and visuals, sound ranges (`SoundRangeSource`), and the thread pool.

The server passes in what it read from a tree; tests pass text configs and a world in memory. The crate reads no build
identity and uses only the thread pool it is given. `GameState::start_loop` (`run/`) starts every run's loop, from the
state's tick at the game's rate.

## Visibility

An item is `pub` and exported from the crate root when another crate's code or tests name it; otherwise it is
`pub(crate)`. A type that only appears in a public item's signature is `pub` without the root export.

## Dependencies

The crate depends on no crate that opens a tree, its configs or its levels: not `xrf-vfs`, `xrf-ltx-project`,
`xrf-level-source` or `xrf-session`; the game's tier test enforces this. Visuals and configs needed later come from the
sources it is given (`SkeletonSource`, `ShellSource`, `SoundRangeSource`, `ConfigSource`).

It also depends on no window, input, renderer, world, level presentation, audio, overlay, UI, settings, console or
developer tools crate: not `wgpu`, `naga`, `sdl3`, `egui`, `cpal`, `xrf-audio`, `xrf-renderer*`, `xrf-world`,
`xrf-level-presentation`, `xrf-game-platform`, `xrf-game-overlay`, `xrf-game-ui`, `xrf-game-settings`,
`xrf-game-console`, `xrf-game-devtools` or `xrf-game-endpoint`. Its thread pool comes through `xrf-job`.

## Fixtures

The `fixtures` feature builds the `fixtures` module for dependent crates' tests; a normal build never enables it. It has
test games on a field of stalkers (flying, walking, on a patrol, in a squad, over a travel graph), an armed game,
configs from text, a world in memory with the digest it opens at, the walk of the digest and recording tests, digest
checks, a loop started over a game, and shared helpers.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-state
```

These tests pin the state's digest and saved form:

| Test                                | Pins                              |
| ----------------------------------- | --------------------------------- |
| `src/tests/game_state_digest.rs`    | A fixed flight's digest.          |
| `src/tests/game_start.rs`           | A game started from text configs. |
| `src/tests/game_walk_digest.rs`     | The walk repeating exactly.       |
| `src/tests/game_state_serialize.rs` | The parts a save records.         |
| `src/tests/game_saved.rs`           | Saves loaded back in place.       |
