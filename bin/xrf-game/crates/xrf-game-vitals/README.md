# xrf-game-vitals

Creature condition beyond health, as X-Ray's `CActorCondition` keeps it: stamina, hunger and alcohol. `Vitals` keeps
no state; it steps the game's `Stamina` and `CreatureAttributes` rows using `StaminaConfig`, `MetabolismConfig` and the
`AttributeRegistry`.

## Stamina

A `Stamina` row holds power from 0 to 1 and two latches. Each latch turns on below one threshold and off only above a
higher one:

- **cannot sprint**, which also blocks jumping;
- **cannot walk**.

Limping, which blocks running, comes from stamina and health together, so health keeps its latch
([xrf-game-health](../xrf-game-health/README.md#limping)); `StaminaConfig` holds the stamina's thresholds.

`StaminaConfig` is read from the section that `[actor] condition_sect` names.

Movement never reads a stamina row. The game builds each mover's `MovementCapabilities`
([xrf-game-contract](../xrf-game-contract/README.md)) from the row:

- move, unless exhausted or overloaded;
- run, unless limping;
- sprint and jump, unless winded.

A mover with no row may do all four.

## Each step

1. **Metabolism** (`satiety_v`, `alcohol_v`): before any exertion, every creature with a stamina row grows hungrier
   over the tick's game time while fed, and its alcohol level changes by its rate. Both stay between 0 and 1 in the
   attribute row. A starved, sober creature is left alone.
2. **Exertion:** `Vitals::step` takes the tick's `StaminaExertion`s from
   [xrf-game-contract](../xrf-game-contract/README.md) (what each mover did over game time, and whether it jumped).
   Walking spends by activity, standing restores, and a jump spends once. Satiety restores power by `satiety_power_v`,
   as modifiers change it, times the satiety left after hunger.
3. **Hits:** each `StaminaLoss` costs the hit's power times the condition's `power_hit_part` (radiation excepted), as
   health reports it.
4. **Instant changes** to stamina (`CreatureAttributeChange` of `power`) apply last.

## Worn gear and load

- **Gear:** walking and jumping costs are scaled by the engine's power-loss factor: the mean `power_loss` of the worn
  outfit, helmet and backpack (nearly zero for slots not worn), halved and raised by a quarter. Bare skin pays a
  quarter, and outfits of `power_loss` 0.1 pay less. Standing restores in full.
- **Load:** the game sets each row's `StaminaLoad` before its mover steps: carried weight, `max_weight`, the outfit's,
  backpack's and artefacts' additions, and the worn gear. Walking and jumping cost more by the share of the carry limit
  used, times `overweight_walk_k` or `overweight_jump_k` beyond it. Carrying more than `max_walk_weight` plus the
  additions stops walking.

Not modelled: the drain on maximum power under load.

## Checks

Run `cargo test --locked -p xrf-game-vitals` from the repository root.
