# xrf-game-attributes

Creature condition as named attributes, modelled on Unreal's Gameplay Ability System. Each attribute has a base value
and a current value: the base with the modifiers of active effects applied. A lasting effect never writes a base, so its
change ends when the effect does. An instant effect does, as do the systems and the console's `attributes set`.

The crate holds data only, with no system: effects write modifiers, and the systems that act on a value read it.

## Parts

- **`AttributeRegistry`** lists every attribute a game knows. The built-in ones have `AttributeId` constants: satiety,
  radiation, alcohol, health, stamina, wounds, the health, wound, stamina and radiation rates, and carry weight. A
  game's definitions make more (`declare`): each damage type brings `immunity_<type>` and `protection_<type>`. Ids hold
  within one game; saves use the attribute's name.
- **`AttributeName`** is an attribute as a definition file writes it. `AttributeRegistry::resolve` finds it once the
  registry holds every attribute, and a name that no attribute has fails the load.
- **`AttributeBase`** says where a base comes from:
  - **stored:** kept in the creature's row, starting from its default;
  - **configured:** given by the owning system from its config, such as a rate or an immunity;
  - **owned:** kept by another system (health, stamina, wounds) and changed only through `CreatureAttributeChange`s,
    which that system applies each tick.
- **`AttributeModifier`** adds to the base or multiplies it. Modifiers sum per attribute into an `AttributeAggregate`.
  All additions apply before any factor, then the attribute's range clamps the result. Immunities never fall below 0, so
  a boost can never make a hit heal.
- **`CreatureAttributes`** is a creature's row: stored bases that differ from their defaults, and the aggregates, both
  sorted by attribute so the row saves the same whatever order it was written in.
- **`AttributeValues`** reads one creature's current values. A creature without a row reads every base unchanged and
  every stored attribute at its default.

## Checks

Run `cargo test --locked -p xrf-game-attributes` from the repository root.
