# xrf-game-vitals

Creatures' condition beyond health as monolith's `CActorCondition` keeps it, stamina first. `Vitals` is a stateless
rule stepped over the game's `Store<Stamina>` rows with the game's `StaminaConfig`; the game owns the rows and the
config.

- `Stamina` is a row: the power value from 0 to 1, with three latches that switch on below a threshold and off only
  above a higher one: unable to sprint (which also refuses a jump), unable to walk, and limping (which refuses a run).
  `StaminaConfig` is read from the section `[actor] condition_sect` names.
- `Vitals::step` takes the tick's `StaminaExertion`s, what each mover's step did (`StaminaActivity` over game seconds,
  and whether it jumped), then its `StaminaLoss`es, each hit's cost. A walking step spends by activity
  (`ConditionWalk`, `ConditionStand`), a jump spends once (`ConditionJump`), and satiety restores (`UpdateSatiety`;
  it stays full until food exists). A hit costs its power by the condition's `power_hit_part` (`ConditionHit`,
  radiation excepted), which health reports on each damage.
- **Worn gear:** walking and jumping costs pass monolith's power-loss factor (`HitPowerEffect`): the mean of the worn
  outfit's, helmet's and backpack's `power_loss` (`WornPowerLoss`, nearly zero for gear not worn), halved and raised by
  a quarter, so bare skin pays a quarter and Anomaly's 0.1 outfits pay less again. Standing restores in full.
- **Load:** the game sets each row's `StaminaLoad` before its mover steps: carried weight, `max_weight` and the
  outfit's, backpack's and artefacts' additions, and the worn gear. Walking and jumping cost more by the share of
  `MaxCarryWeight` carried, times `overweight_walk_k` or `overweight_jump_k` past it, and more than `max_walk_weight`
  plus the additions refuses a walk (`IsCantWalkWeight`). The maximum power's drain under load is not modelled.

## Checks

Run `cargo test --locked -p xrf-game-vitals` from the repository root.
