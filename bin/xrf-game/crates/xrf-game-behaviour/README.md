# xrf-game-behaviour

What creatures decide to do. A controller reads the world through the stores it is handed and asks creatures' bodies
for what it wants in two forms, both rows of [xrf-game-contract](../xrf-game-contract/README.md): the `CreatureIntent`,
which holds what is held (keys, heading, aim), and the `CreatureRequests`, each asked once and taken once.

The crate sits below the game's state and cannot reach `GameState`, so a decision reads and changes only what the
state's think phase hands it. It may read the systems' rows, such as an `Inventory`; no system knows it.

## Attack

- **`AttackOrder`** is a creature told to attack: its target and the tick the order was given. The state keeps the
  orders as a store of its own, saves them, and gives or takes them back by its attack command, which also makes the
  attacker a holder of firearms.
- **`AttackController`** is a fixed controller standing in for a decision layer. Each tick, for each order whose
  attacker and target both live, it aims from the attacker's eye at the target's chest. Every `PERIOD` ticks from the
  order's tick it pulls the trigger, releasing it the next tick, or reloads when the magazine in hand is empty. It keeps
  no state.

## Checks

The controller is tested through the state's whole step, with real weapons and bullets: run
`cargo test --locked -p xrf-game-state` from the repository root.
