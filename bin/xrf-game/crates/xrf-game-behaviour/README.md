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
  was met by, the tick, where it stood then, and how strong it was. The memory holds one stimulus a subject and sense:
  a newer one replaces it, and within a tick the strongest stays. It judges nothing: who is an enemy, or how old a fact
  may be, is for its reader. The state keeps the memories as a store, saved and digested. A creature has a row from its
  first stimulus until it dies or goes offline; the player never has one. The inspector panel shows it, and `game_read`
  `object` as `memory`, the newest first.
- **`Perception`** turns the tick's hits into stimuli, as X-Ray's `CHitMemoryManager` does, after the scripts that may
  still kill and before the tick's channels are emptied. The strength is the hit's power as the before-hit guards left
  it, whatever health it took. A creature's hit on itself, as a fall, and a hit by no creature are not remembered; a
  striker dead by then is.
- **`PerceptionConfigs`** are read once from the system config: how many strikers each section remembers
  (`DynamicHitCount`), one where a section names none, as X-Ray defaults. At the cap the oldest leaves.

## Checks

Memories and the configs are tested here: run `cargo test --locked -p xrf-game-behaviour` from the repository root.
The controller is tested through the state's whole step, with real weapons and bullets, and so is a creature
remembering the player's shot: run `cargo test --locked -p xrf-game-state`.
