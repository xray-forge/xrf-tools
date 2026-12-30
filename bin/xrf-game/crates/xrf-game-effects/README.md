# xrf-game-effects

Effects on creatures, modelled on Unreal's Gameplay Effects. An effect is defined once, applied to a creature at once or
for a while, stacked by group, and summed into the creature's attribute modifiers
([xrf-game-attributes](../xrf-game-attributes/README.md)).

`Effects` keeps no state. It works over the world's `ActiveEffects` and `CreatureAttributes` rows with the game's
`EffectDefinitions` and `AttributeRegistry`.

## Definitions

An effect is a definition of kind `effect` ([xrf-game-definition](../xrf-game-definition/README.md)), which saves and
scripts know by its name:

```ltx
[effect.medkit_health]
duration = 10
modifiers.1.attribute = health_restore
modifiers.1.magnitude = 0.01
stacking.group = health
```

- `duration` is a number of seconds, `infinite` until the effect is removed, or `instant` (the default).
- `clock` says which seconds those are: `simulation` (the default), seconds of play whatever the time factor, or `game`,
  seconds of the world's day.
- `changes` apply once, when the effect is put on. `modifiers` hold while it lasts. Each adds, unless its `operation` is
  `multiply`.
- `stacking.group` names the group of the effect. Only one effect of a group is on a creature at a time, and an effect
  without a group is alone in its own.
- `stacking.policy` is `replace` (the default), `extend_duration`, or `stack` up to a `limit`.

`EffectDefinitions::read` finds the attributes in the game's registry, so an effect may change those of a damage type
(`immunity_bullet`). It reports a failure at the line of an attribute that the game lacks and of every part that would
change nothing: a change to a rate or a factor, a modifier on health, stamina or wounds, modifiers of an instant effect,
a clock without a duration, and a limit without the `stack` policy.

An item's definition names the effects a use of it puts on.

## Applying

`Effects::apply` puts an effect on a creature:

- Instant changes to stored attributes go to the creature's row. Changes to owned attributes (health, stamina, wounds)
  go out as `CreatureAttributeChange`s for the owning system.
- A lasting effect takes its group's slot by the group's policy: replace, extend, or stack up to a limit. A different
  definition in the same group is replaced.

An `ActiveEffect` keeps its `EffectSource` (an item used, or a command given to the game), the tick it was applied at
and its `EffectEnd`, a moment on the effect's clock. None of them changes as time passes. An effect put on again takes
the source and the tick of the last time, also where its policy extends or stacks it.

Whoever changes effects outside the resolve phase leaves an `EffectRequest` in the creature's `EffectRequests` row.
`Effects::answer` makes the requests in the order given and drops those of a creature that has died.

The inspector panel and `game_read` `object` show each effect on an online creature with its source, its time left and
its modifiers. They show each stored attribute with its base and value, and the sums of the modifiers on it. An
attribute whose base a config gives shows while an effect modifies it, by the sums alone.

## Ending

An effect ends in one of three ways, and its creature's modifiers are then summed again:

- **Its time runs out.** `Effects::step` compares each end with the present and writes nothing until one has come.
- **It is removed.** `Effects::remove` takes an `EffectQuery`: every effect, one by its id, those of a source, or that
  of a group.
- **Its creature ends.** `Effects::forget` removes every effect of a creature that died, went offline or was released.

The clock is that of the effect's duration alone. The rates an effect raises run in game time whatever its clock, so a
change of the time factor changes what an effect of the `simulation` clock gives in all.

Each application, replacement, expiry and removal is an `EffectEvent` with the effect's source, for scripts and the HUD.
The console's `effects events` and `game_read` `effect_events` list the latest of the 1,000 kept, and `effects status`
counts the effects on creatures now.

## Checks

Run `cargo test --locked -p xrf-game-effects` from the repository root.
