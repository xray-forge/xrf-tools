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

- `duration` is a number of seconds, `infinite` until its source takes it off, or `instant`, the default.
- `changes` are made once, as it is put on; `modifiers` hold while it lasts, each an `add` unless its `operation` is
  `multiply`.
- `stacking` names the `group` whose effects stand in for each other, the effect alone without one, and the `policy`:
  `replace` (the default), `refresh_duration`, `extend_duration`, or `stack` up to a `limit`.

`EffectDefinitions::read` fails a definition that would change nothing, at the line to blame: a change to a rate or a
factor, a modifier on a value no system reads modifiers of (health, stamina, wounds), modifiers of an instant effect, or
a limit under another policy than `stack`.

An item's definition names the effects a use of it puts on.

## Applying

`Effects::apply` puts an effect on a creature:

- Instant changes to stored attributes go to the creature's row. Changes to owned attributes (health, stamina, wounds)
  go out as `CreatureAttributeChange`s for the owning system.
- A lasting effect takes its group's slot by the group's policy: replace, refresh, extend, or stack up to a limit. A
  different definition in the same group is replaced.

## Stepping

`Effects::step` counts lasting effects down in real seconds (the loop's step), as X-Ray counts boosters, while the rates
they raise run in game time. Using one clock for both would change every item's total effect. An expired effect comes
off, and its creature's modifiers are summed again.

Each application, replacement and expiry is an `EffectEvent`, for scripts and the HUD.

## Checks

Run `cargo test --locked -p xrf-game-effects` from the repository root.
