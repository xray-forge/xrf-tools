# xrf-game-health

Health of creatures under hits, wounds and time, by X-Ray's single-player rules. It runs in the game loop, so a replay
gives the same damage.

## Creature definitions

Two kinds of definition ([xrf-game-definition](../xrf-game-definition/README.md)) say how creatures take hits, bleed and
heal. A `creature` definition names one of each, so many creatures may share them.

```ltx
[creature.boar_normal]
type = monster
health = boar
immunities = boar_immunities_normal

[creature_health.boar.condition]
bleeding_rate = 0.04
min_wound_size = 0.01

[creature_health.boar.hit_scales]
default.hit = 0.5
default.wound = 0.3
groups.1.bones = bip01_head
groups.1.hit = 1.5
groups.1.wound = 0.3

[creature_health.boar.skin]
armor = 0.7
hit_fraction = 0.4

[hit_immunities.boar_immunities_normal]
factors.bullet = 0.5
```

- `condition` holds the shares of a hit taken from health and stamina, the last chance, and the rates of bleeding, wound
  healing, health and radiation. `hunger` lets satiety change health, and `limp` makes a creature of low health limp.
  Only the actor has either in Call of Pripyat.
- `hit_scales` scales a hit by the group its bone is in, else by the default. A group names bones,
  [zones of the body](#body-zones) or both.
- `skin` is a hide that every hit of a type with the armour rule `plates` meets, such as a bullet. Any field of it gives
  the creature one.
- `hit_immunities` multiplies the power of the hits of each damage type. A type left out has the factor of the type it
  [derives from](#damage-types), else is taken whole.

Nothing harms a creature that names no health, such as a crow.

## Damage types

No damage type is named in this crate's rules. The caller builds a `DamageRules` table, a `DamageRule` for each type
that the game declares: how armour answers it (`ArmorRule`), whether it takes health and stamina, the attribute it adds
to, whether the bone scales it, whether it opens a wound, and the attributes whose modifiers weaken it. Immunities,
protection and wear are `DamageTypeValues`, numbers under the names of those types, and a name that no type has is a
failure.

A type may derive from another, as a mod's `frost` from `burn`. Every table made for `burn` then answers frost too. A
value for frost is the first of these:

1. the one that the game sets for this creature ([overrides](#overrides)) under `frost`;
2. the one that the table gives under `frost`;
3. what the first two give under `burn`;
4. none: a factor of 1, or a protection and wear of 0.

Modifiers of both types then change it together, so what helps against burns helps against frost.

## Body zones

A `body_zone` ([xrf-game-contract](../xrf-game-contract/README.md)) names bones once for every armour, hit scale and
stagger. Those with a skeleton of their own, as each monster has, may list bones instead.

```ltx
[body_zone.head]
bones = bip01_neck, bip01_head

[armor.stalker_outfit]
bullets.hit_fraction = 0.75
bullets.plates.1 = { zones = [body], armor = 0.1 }
bullets.plates.2 = { zones = [head], bones = [bip01_spine2], armor = 0.3 }
```

A bone may be in several zones, so a tree can have a zone of the whole body beside one of the arms. In one list of
plates or groups a bone counts once: covering it again is a failure, and so is a plate or a group without bones.

## Configs

`HealthConfigs` joins the definitions with what is still read from the tree's configs, the rank of stalkers: they take
hits scaled between `[ranks_properties]`'s novice and experienced factors (`RankImmunity`).

## Overrides

`HealthOverrides` are values that the game sets for one creature, its player, in place of the creature's own: the
immunity to each damage type, the last chance, and a multiplier of every hit it takes. What is left out keeps the
creature's value. They stand over a visual's immunities too, and modifiers change an override as they would the
creature's own. The caller passes them to each view of health, so nothing of them is kept or saved here.

## Armour definitions

The protection of an outfit or helmet is an `armor` definition, which the entity of the item refers to. A
[visual](#visual-definitions) may name one too.

```ltx
[armor.stalker_outfit]
bullets.hit_fraction = 0.75
bullets.plates.1.bones = bip01_spine, bip01_spine1
bullets.plates.1.armor = 0.1

[armor.stalker_outfit.protection]
burn = 0.065
cut = 0.15

[armor.stalker_outfit.wear]
burn = 0.03
bullet = 0.015
```

- `bullets.hit_fraction` is required: the share of its power a stopped bullet keeps.
- A plate gives one armour to its bones and those of its [zones](#body-zones). Every other bone has
  `bullets.default_armor`, by default 0.
- `protection` is taken off a hit of a type whose armour rule is `flat`, and `wear` is the condition lost to a hit of
  power 1. A type left out has the value of the type it derives from, else 0, so armour without `wear` never wears. A
  protection from a type that only plates stop, or either value for a type that no armour stops, is a failure, since no
  hit would read it.
- An outfit or helmet without armour gives a warning, and so does an entity with armour that no slot wears.

## Visual definitions

A stalker's clothes are part of its model, so its visual can protect it. A `creature_visual` definition takes the name
of the visual, with a dot between directories, and names an `armor`, `hit_immunities` or both:

```ltx
[creature_visual.actors.stalker_neutral.stalker_neutral_1]
immunities = low_resistance
armor = stalker_neutral_1
```

- The immunities replace the creature's own.
- The armour stands under any outfit and helmet, always at full condition, and nothing wears it.
- `CreatureVisualDefinition::get_name_of` gives the name of a visual's definition: lower case, with `_` for a character
  that no name holds, such as a space.
- Only stalkers are weighed by their visuals, as in X-Ray. A visual without a definition changes nothing.

## Hits

A `Hit` (from [xrf-game-contract](../xrf-game-contract/README.md)) names the target, the attacker, the weapon, the bone,
the damage type, the power and the armour piercing. Its power is reduced in this order:

1. by the stalker's rank;
2. by the armour of a stalker's visual or, for a type with the armour rule `plates`, by the hide of a monster (see
   below);
3. by each worn armour, in the order of the slots;
4. by the protection from its type that modifiers give;
5. by the immunity to its type, as modifiers change it;
6. by the damage taken that the game sets for the creature;
7. by the `health.hit` modifier hook (a script's `CBeforeHitAfterCalcs`).

`CreatureDamageModel` weighs a hit in this order in one function that changes nothing. Its `CreatureHarm` lists a
`HitStep` for each stage that changed the power, with the power it left, the worn armour it met, and the worn items
whose modifiers took part; those of timed effects are only in the sum. `Health::preview` weighs a hit that does not
land, without the script's hook, which is called for hits that do. The console's `damage events` and `game_read`
`damage_events` list the latest of the 1,000 hits kept, `damage table` and `damage_table` preview one of each type, and
`hit` lands one. `CreatureHarm::count_hits` counts how many such hits kill, for them and for the
[time to kill](../../README.md#time-to-kill).

The type says what the power left does. One that takes health takes it times the condition's health share, and times the
bone's hit scale if the bone scales it. One that fills an attribute adds its power there, as radiation does. One that
opens a wound opens it with that power times the bone's wound scale.

**Bullets against armour:** a bullet whose piercing exceeds the armour keeps the share it passes by, divided by the AP
scale and held between the hit fraction and the full hit. A bullet that does not pierce keeps the hit fraction. On a
monster the same rule applies without the AP scale, never going below the hit fraction.

## Worn armour

`WornArmor` is the armour of an item that a creature wears, in whatever slot, at the item's condition. The caller lists
the worn items (`CreatureEquipment`).

- Under the rule `plates`, a bone without armour takes the whole hit; otherwise the rule above applies, `piercing_scale`
  being the AP scale, or bands of piercing where the armour gives `bullets.piercing_bands`.
- Under the rule `flat`, the hit loses the protection times the condition times the type's `armor_share`: all of it, or
  a tenth for the types that X-Ray scales down.
- Under the rule `none`, the hit passes whole and wears nothing.
- Each piece wears by the power reaching it times its `wear` to the damage type, before the next hit.

## Wounds

`CreatureWounds` holds one `CreatureWound` per bone, with a size per damage type. Wounds open on living creatures only,
each sized by a random factor between 0.5 and 1.5, keyed by the game seed and tick.

Each tick, over the tick's game time, a living online creature:

- bleeds the summed size of its wounds, times its bleeding factor (at most 10), times its bleeding rate;
- loses health for the radiation it holds, at its radiation health rate;
- regains health at its restore rate;
- gains health from satiety above the critical level, or loses it below, in proportion to the distance from it;
- heals each damage type of a wound by its healing rate. One below the smallest size closes fully.

Going offline forgets all wounds.

## Limping

An online creature limps once its health falls below `limp.begin` or its stamina below `limping_power_begin`. It stops
once both are above their end thresholds (`limp.end`, `limping_power_end`), as X-Ray's single latch does. A limping
creature has a row in `HealthStores::limping`, and can walk but not run. Call `Health::limp` after the tick changed both
health and stamina.

## Applying health

- **Instant changes:** health applies the tick's `CreatureAttributeChange`s to `health` and `wounds`, and leaves other
  attributes to their owners. A living creature gains or loses that health along with the tick's damage, and each damage
  type of a wound closes by its size at once, before the tick's hits open new ones. The dead take none.
- **Damage:** `Health` sums each creature's losses and bleeding over a tick and applies them in id order. A creature
  whose health is above its killing threshold survives a loss that would take it below 0: it is left at its last-chance
  health and takes no harm for a while. Other losses apply in full. Health stays between -0.01 and 1.
- **Reports:** each hit comes back as a `CreatureDamage`: whether the creature was alive, spared or already dead, and
  its `CreatureHarm`, with the steps, the health it takes and the stamina it costs (`stamina_share` of the power after
  armour, for a type that takes stamina; vitals spends it), then the wound it opened and the creature's health after.
  Hits on objects that are not creatures are dropped.
- **Deaths:** each creature that went from alive to dead this step is a `CreatureDeath`, naming the attacker and weapon
  of its last hit, whatever took its health: as in X-Ray, one that bleeds out names who shot it. The hit is kept in
  `HealthStores::last_hits` until the creature dies or goes offline, however long ago it was. A creature set to zero
  health outside a hit (by a script) dies at the next step.

## Attributes

Each creature's attribute row ([xrf-game-attributes](../xrf-game-attributes/README.md)) adjusts its hits and rates:
effects change its immunities, its protections, and the rates of its health, wounds and radiation, and so do the items
it wears, with or without a row. Stored radiation harms the creature and decays by its `radiation_rate`, while
`radiation_gain` adds to it, or cleanses where it is negative; the tick's hits add to it afterwards. Stored
satiety feeds or starves it.

## Damage model

`Health::get_damage_model` returns everything that weighs the hits on one creature now. The inspector panel and
`game_read` `object` show it as `damageModel`, beside the wounds from `Health::get_wounds`.

## Checks

Run `cargo test --locked -p xrf-game-health` from the repository root.
