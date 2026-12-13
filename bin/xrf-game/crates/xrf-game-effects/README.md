# xrf-game-effects

Effects on creatures, modelled on Unreal's Gameplay Effects. An effect is defined once, applied to a creature at once or
for a while, stacked by group, and summed into the creature's attribute modifiers
([xrf-game-attributes](../xrf-game-attributes/README.md)).

`Effects` keeps no state. It works over the world's `ActiveEffects` and `CreatureAttributes` rows with the game's
`EffectDefinitions` and `AttributeRegistry`.

## Definitions

An `EffectDefinition` has:

- a key that saves and scripts name it by;
- a duration: instant, timed, or until its source removes it;
- instant changes, and modifiers held while it lasts;
- a stack group and a stacking policy.

An item's section names the effects using it applies (`EffectDefinitions::get_item`).

## X-Ray items

`EffectDefinitions::read` reads every `S_FOOD` section (food, medkits, antirad, drinks) as X-Ray's
`CEatableItem::UseBy` applies it:

- one instant effect, keyed by the section, from its `eat_*` changes and `wounds_heal_perc`;
- one lasting effect per booster above 0, keyed `<section>:<booster key>`, lasting `boost_time`. Boosters of a kind
  share a stack group with the replace policy, so a new booster replaces the old one of its kind from any item.

Immunity boosters lower the immunity; the others raise their rate, weight or protection.

Not modelled (logged at debug level): `eat_max_power`, since stamina has no maximum yet, and `apply_time_sec`, since
changes apply at once.

## Applying

`Effects::apply` puts an effect on a creature:

- Instant changes to stored attributes go to the creature's row. Changes to owned attributes (health, stamina, wounds)
  go out as `CreatureAttributeChange`s for the owning system.
- A lasting effect takes its group's slot by the group's policy: replace, refresh, extend, or stack up to a limit. A
  different definition in the same group is replaced.

At game start, `EffectDefinitions::add` refuses a definition that would change nothing, such as an instant change to a
configured or unknown attribute, or a modifier on an owned one. The reader logs a warning for each.

## Stepping

`Effects::step` counts lasting effects down in real seconds (the loop's step), as X-Ray counts boosters, while the rates
they raise run in game time. Using one clock for both would change every item's total effect. An expired effect comes
off, and its creature's modifiers are summed again.

Each application, replacement and expiry is an `EffectEvent`, for scripts and the HUD.

## Checks

Run `cargo test --locked -p xrf-game-effects` from the repository root.
