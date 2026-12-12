# xrf-game-effects

Effects on creatures, as Unreal's Gameplay Ability System applies Gameplay Effects: data read once, put on a creature
instantly or for a while, stacked by group, and summed into the creature's attribute modifiers
(`xrf-game-attributes`). `Effects` is a stateless rule over the world's `Store<ActiveEffects>` and
`Store<CreatureAttributes>` rows with the game's `EffectDefinitions` and `AttributeRegistry`.

- **Definitions** (`EffectDefinition`): a key saves and scripts name it by, a duration (instant, a time, or until its
  source takes it off), instant changes, modifiers held while it lasts, and a stack group with its policy. An item's
  section names the effects using it applies (`EffectDefinitions::get_item`).
- **X-Ray's items** (`EffectDefinitions::read`): every `S_FOOD` section (food, medkits, antirad, bottles) reads as
  `CEatableItem::UseBy` applies it: one instant effect of its `eat_*` changes and `wounds_heal_perc`
  (`SMedicineInfluenceValues`), keyed by the section, then one lasting effect per booster above 0 (`SBooster`), keyed
  `<section>:<booster key>`, lasting `boost_time`, in its booster's stack group with the replace policy, so a booster of
  a kind replaces that kind from any item, as `CActorCondition::ApplyBooster` does. Immunity boosters lower the
  immunity; the rest raise their rate, weight or protection. Not modelled, logged at debug: `eat_max_power` (stamina
  has no maximum yet) and `apply_time_sec` (changes apply at once).
- **Applying** (`Effects::apply`): instant changes to stored attributes go to the target's row; those to owned ones
  (health, stamina, wounds) go to the context's changes, each a `CreatureAttributeChange` the keeping system takes;
  `EffectDefinitions::add` refuses, at the game's start, a definition whose part would change nothing (an instant
  change to a configured or unknown attribute, a modifier on an owned or unknown one: `EffectRefusal`), and the reader
  warns of each. A lasting effect takes its group's
  place by its policy: replace, refresh, extend or stack to a limit; another definition in the group is replaced.
- **Stepping** (`Effects::step`): lasting effects count down in real seconds, the loop's step, as X-Ray counts boosters
  while the rates they raise run in game time; one clock would change every item's total effect. An effect whose time
  ran out comes off, and its creature's modifiers are summed again.
- **Events** (`EffectEvent`): applied, replaced and expired, for scripts and the HUD.

## Checks

Run `cargo test --locked -p xrf-game-effects` from the repository root.
