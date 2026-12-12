# xrf-game-attributes

Creatures' condition as named attributes, as Unreal's Gameplay Ability System keeps them: each has a base and a current
value, the current one the base with the modifiers of active effects applied, so an effect never writes a base and its
change ends with it. Game crates under `bin/xrf-game` may depend on it beside `xrf-game-loop`, `xrf-game-objects` and
`xrf-game-world`. It holds data only, no system: effects write the modifiers, the systems that act on a value read it.

- **The registry** (`AttributeRegistry`): every attribute a game knows, an open list. The built-in ones sit at their
  `AttributeId` constants (satiety, radiation, alcohol; health, stamina and wounds; the health, wound, stamina and
  radiation rates; the carry weight; an immunity per hit kind; the zone protections); a tree may declare more after
  them. An id holds within one game; saves name an attribute by its registry name.
- **Where a base comes from** (`AttributeBase`): a stored attribute's base is kept in the creature's row from its
  default; a configured one's is given by the system reading it from its own config (a rate, an immunity); an owned
  one is kept by another system (health in the record, stamina in its row, wounds in health) and changes only by
  instant changes (`CreatureAttributeChange`: a creature, an attribute, an amount) that system takes from the tick's.
- **Modifiers** (`AttributeModifier`, `ModifierOperation`): an addition to the base or a factor, summed per attribute
  into an `AttributeAggregate`. Every addition applies before any factor, then the attribute's range holds the result.
  Immunities never fall below 0, where X-Ray's `GetHitImmunity() - boost` would let a boosted hit heal.
- **A creature's row** (`CreatureAttributes`): the stored bases changed from their defaults and the aggregates, both
  sorted by attribute, so a row digests alike whatever order it was written in. `AttributeValues` reads one creature's
  current values; a creature without a row reads every base unchanged and every stored attribute at its default.

## Checks

Run `cargo test --locked -p xrf-game-attributes` from the repository root.
