# xrf-game-attributes

Creature condition as named attributes, modelled on Unreal's Gameplay Ability System. Each attribute has a base value
and a current value: the base with the modifiers of worn items and active effects applied. Neither writes a base, so a
change ends when the item comes off or the effect ends. An instant effect does write one, as do the systems and the
console's `attributes set`.

The crate holds data only, with no system: effects write modifiers, and the systems that act on a value read it.

## Parts

- **`AttributeRegistry`** lists every attribute a game knows. The built-in ones have `AttributeId` constants: satiety,
  radiation, alcohol, health, stamina, wounds, carry weight, and the rates at which health, wounds, stamina, satiety and
  radiation change. A game's definitions make more (`declare`): each damage type brings `immunity_<type>` and
  `protection_<type>`, and the firearms bring those of the weapon in hand, `weapon_recoil` among them. Ids hold within
  one game; saves use the attribute's name.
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
- **`AttributeModifierDefinition`** is a modifier as a definition file writes it, in an effect or in an item's gear.
  `AttributeRegistry::resolve_modifier` finds its attribute, and refuses an owned one, which nothing reads modifiers of.
- **`AttributeSource`** lists the standing modifiers on what wears items, a creature or a weapon. They are never
  stored: a source works them out from the world's rows whenever a system asks for a creature's values, so nothing is
  put on or taken off as those change, and a save has nothing to keep in step.
- **`CreatureAttributes`** is a creature's row: stored bases that differ from their defaults, and the aggregates, both
  sorted by attribute so the row saves the same whatever order it was written in.
- **`AttributeSources`** is the registry with the game's sources, which the systems take to read a creature's values.
- **`AttributeValues`** reads one creature's current values. A creature without a row has every stored attribute at its
  default. `get_joined` sums the modifiers of several attributes into one value, as for a damage type and the one it
  derives from.

## Order of a sum

A sum of floats depends on its order, and two runs of one game must agree to the last bit. So the order is a contract:

1. Each source sums its own modifiers from zero.
2. The sums join the base one after another, in the order of the sources.
3. The sum of the timed effects, kept in the creature's row, joins last. Steps 2 and 3 repeat for each further attribute
   of a joined value.
4. Every factor applies, then the range of the attribute, the first of a joined value.

## Checks

Run `cargo test --locked -p xrf-game-attributes` from the repository root.
