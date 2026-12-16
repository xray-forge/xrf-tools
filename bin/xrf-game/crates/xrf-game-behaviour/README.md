# xrf-game-behaviour

What creatures remember, and what they decide to do. A controller reads the world through the stores it is handed and
asks creatures' bodies for what it wants in two forms, both rows of [xrf-game-contract](../xrf-game-contract/README.md):
the `CreatureIntent`, which holds what is held (keys, heading, aim), and the `CreatureRequests`, each asked once and
taken once.

The crate sits below the game's state and cannot reach `GameState`, so a decision reads and changes only what the
state's think and perceive phases hand it. It may read the systems' rows, such as an `Inventory`; no system knows it.

## Attack

- **`AttackOrder`** is a creature told to attack: its target and the tick the order was given. The state keeps the
  orders as a store of its own, saves them, and gives or takes them back by its attack command, which also makes the
  attacker a holder of firearms.
- **`AttackController`** is a fixed controller standing in for a decision layer. Each tick, for each order whose
  attacker and target both live, it aims from the attacker's eye at the target's chest. Every `PERIOD` ticks from the
  order's tick it pulls the trigger, releasing it the next tick, or reloads when the magazine in hand is empty. It keeps
  no state.

## Perception

- **`CreatureMemory`** is what a creature remembers of those it met, as `Stimulus` facts: the subject, the `Sense` it
  was met by, the tick, where it stood then, and how strong it was. The memory holds one stimulus a subject and sense,
  each kind of sound a sense of its own, so a step never hides a shot: a newer one replaces it, and within a tick the
  strongest stays. It judges nothing: who is an enemy, or how old a fact may be, is for its reader. The state keeps the
  memories as a store, saved and digested. A creature has a row from its first stimulus until it dies or goes offline;
  the player never has one. The inspector panel shows it, and `game_read` `object` as `memory`, the newest first.
- **`Perception`** turns the tick's hits and sounds into stimuli, after the scripts that may still kill and before the
  tick's channels are emptied. What was heard is worked out whole before any of it is remembered.
- **Hits** follow X-Ray's `CHitMemoryManager`. The strength is the hit's power as the before-hit guards left it,
  whatever health it took. A creature's hit on itself, as a fall, and a hit by no creature are not remembered; a striker
  dead by then is.
- **Sounds** are the tick's cues. Every living online creature but the player and the maker, itself a creature, hears
  one within its range times its volume, the volume counted up to 1. The strength is `(1 - distance / range) * volume`,
  then weighed by the listener (`CreatureHearing`):
  - a stalker multiplies it by the factor of each family the sound is of (`weapon`, `item`, `npc`, `world`), read from
    the section its `sound_perceive_section` names, and keeps it at `sound_threshold` or over. A draw and a holster are
    of both `weapon` and `item`;
  - a monster, a section naming `SoundThreshold`, hears nothing past `max_hear_dist`, takes a shot at full strength and
    keeps a sound at `SoundThreshold` or over.

  Walls muffle nothing, and no one is left out for being a friend.
- **`PerceptionConfigs`** are read once from the system config: how each section hears, and how many hits
  (`DynamicHitCount`) and sounds of every kind together (`DynamicSoundsCount`) it remembers, 32 of each where it names
  none, as monsters do. At a cap the oldest of those it counts leaves.

## Checks

Memories and the configs are tested here: run `cargo test --locked -p xrf-game-behaviour` from the repository root.
The controller is tested through the state's whole step, with real weapons and bullets, and so is a creature
remembering the player's shot: run `cargo test --locked -p xrf-game-state`.
