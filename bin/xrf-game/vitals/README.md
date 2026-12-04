# xrf-game-vitals

The player's vitals as monolith's `CActorCondition` keeps them, a library the systems call rather than a system: the
game state owns them and lends them to the systems that act on them. Stamina first; health, bleeding and the rest join
it when hits land.

- `Stamina` holds the tree's settings (`StaminaConfig`, read from the section `[actor] condition_sect` names) and the
  power value from 0 to 1, with three latches that switch on below a threshold and off only above a higher one: unable
  to sprint (which also refuses a jump), unable to walk, and limping (which refuses a run).
- Each walking step spends it by activity over game time (`ConditionWalk`, `ConditionStand`), a jump spends it once
  (`ConditionJump`), and satiety restores it (`UpdateSatiety`). Losses pass monolith's power-loss factor, 0.25 with no
  outfit, helmet or backpack. Satiety stays full until food exists.
- **Load:** the game state sets the carried weight each step (`StaminaLoad`: carried, `max_weight` and the outfit's,
  backpack's and artefacts' additions). Walking and jumping cost more by the share of `MaxCarryWeight` carried, times
  `overweight_walk_k` or `overweight_jump_k` past it, and more than `max_walk_weight` plus the additions refuses a walk
  (`IsCantWalkWeight`). The maximum power's drain under load is not modelled.

## Checks

Run `cargo test --locked -p xrf-game-vitals` from the repository root.
