# xrf-game-health

Every creature's health as hits and wounds change it, by X-Ray's single-player rules, run in the game loop so a replay
takes damage the same way.

## Creature definitions

How a creature takes hits, bleeds and heals is in the tree's definition files
([xrf-game-definition](../xrf-game-definition/README.md)), in two kinds that many creatures share. A `creature`
definition, named as its section, names one of each; the game's state declares it, since other systems add theirs to it.

```ltx
[creature.boar_normal]
health = boar
immunities = boar_immunities_normal

[creature_health.boar.condition]
bleeding_rate = 0.04
min_wound_size = 0.01

[creature_health.boar.hit_scales]
default.hit = 0.5
default.wound = 0.3
zones.1.bones = bip01_head
zones.1.hit = 1.5
zones.1.wound = 0.3

[creature_health.boar.skin]
armor = 0.7
hit_fraction = 0.4

[hit_immunities.boar_immunities_normal]
fire_wound = 0.5
```

- `condition` (`CreatureCondition`) is the share of a hit taken from health and stamina, a last chance, and the rates of
  bleeding, wound healing, health regeneration and radiation. With `hunger`, satiety feeds or starves it. With `limp`,
  low health has it limp. Only the actor has either in Call of Pripyat.
- `hit_scales` (`BoneHitScales`) is how a hit counts on each bone: its zone's scales, else the default's. A zone over no
  bone and a bone in two zones are failures.
- `skin` (`SkinArmor`) is a hide that every bullet meets. Writing any field of it gives the creature one.
- `hit_immunities` (`HitImmunities`) multiplies a hit's power by its kind. A kind left out is taken whole.

`CreatureHealthDefinitions` reads both kinds, and `DefinedCreatures` holds what each section's creature names. A creature
section with no definition is warned of: nothing harms its creatures.

## Configs

`HealthConfigs` joins the definitions with what is still read from the tree's configs:

- **Stalker rank:** stalkers take hits scaled between `[ranks_properties]`'s novice and experienced factors
  (`RankImmunity`).
- **Visuals:** a stalker's visual can override its immunities (`[immunities]`) and give per-bone armour
  (`[bone_protection]`: each bone's `factor, armor`, `hit_fraction_npc` and `ap_scale`). The caller reads these from the
  visual's user data (`CreatureVisualConfig::read`).

## Armour definitions

What an outfit or helmet protects from is an `armor` definition of its item's name, in the tree's definition files
([xrf-game-definition](../xrf-game-definition/README.md)). `ArmorDefinitions` holds them by section, and
`HealthConfigs` takes them.

```ltx
[armor.stalker_outfit]
bullets.hit_fraction = 0.75
bullets.plates.1.bones = bip01_spine, bip01_spine1
bullets.plates.1.armor = 0.1

[armor.stalker_outfit.protection]
burn = 0.065
wound = 0.15

[armor.stalker_outfit.wear]
burn = 0.03
fire_wound = 0.015
```

- `bullets.hit_fraction` is required: the share of its power a stopped bullet keeps.
- A plate gives its bones one armour. Every other bone has `bullets.default_armor`, none unless written. A plate over no
  bone and a bone under two plates are failures.
- `protection` is taken off each other kind of hit, and `wear` is the condition a hit of power 1 costs. A kind left out
  is 0, so armour with no `wear` never wears.
- An outfit or helmet with no armour, and armour that is neither's, are warnings.

## Hits

A `Hit` (from [xrf-game-contract](../xrf-game-contract/README.md)) names the target, the attacker, the weapon, the bone,
the hit kind, the power and the armour piercing. Its power is reduced in this order:

1. by the stalker's rank;
2. for a bullet, by the hit bone's armour on a stalker, or by the hide on a monster (see below);
3. by the worn outfit, then the helmet;
4. for radiation, by radiation protection;
5. by the immunity to its kind, as modifiers change it;
6. by the `health.hit` modifier hook (a script's `CBeforeHitAfterCalcs`).

The health lost is that power times the condition's health share, and for burns and wounds also times the bone's hit
scale. Radiation takes no health; it adds its power as radiation instead. A wound, cut or explosion also opens a wound
of that power times the bone's wound scale.

**Bullets against armour:** a bullet whose piercing exceeds the armour keeps the share it passes by, divided by the AP
scale and held between the hit fraction and the full hit. A bullet that does not pierce keeps the hit fraction. On a
monster the same rule applies without the AP scale, never going below the hit fraction.

## Worn armour

`WornArmor` is the outfit and helmet a creature wears (named by the caller as `CreatureEquipment`), each at its item's
condition.

- Against bullets, a bone without armour takes the whole hit; otherwise the rule above applies, `piercing_scale` being
  the AP scale, or bands of piercing where the armour gives `bullets.piercing_bands`.
- Against other kinds, protection drops with condition: by a tenth of it, except for strikes, wounds and explosions.
- Each piece wears by the power reaching it times its `wear` to the hit kind, before the next hit.

## Wounds

`CreatureWounds` holds one `CreatureWound` per bone, with a size per hit kind. Wounds open on living creatures only,
each sized by a random factor between 0.5 and 1.5, keyed by the game seed and tick.

Each tick, over the tick's game time, a living online creature:

- bleeds the summed size of its wounds, times its bleeding factor (at most 10), times its bleeding rate;
- loses health for the radiation it holds, at its radiation health rate;
- regains health at its restore rate;
- gains health from satiety above the critical level, or loses it below, in proportion to the distance from it;
- heals each wound kind by its healing rate. A kind below the smallest size closes fully.

Going offline forgets all wounds.

## Limping

`Health::limp` runs once a tick has changed both health and stamina, whose value and thresholds the game passes it. An
online creature whose health falls below its `limp.begin`, or its stamina below `limping_power_begin`, gets a row
in `HealthStores::limping`. The row stays until both are above their end thresholds (`limp.end`,
`limping_power_end`), as X-Ray's one latch does. While it exists, the game lets the creature walk but not run.

## Applying health

- **Instant changes:** health applies the tick's `CreatureAttributeChange`s to `health` and `wounds`, and leaves other
  attributes to their owners. A living creature gains or loses that health along with the tick's damage, and each wound
  kind closes by its size at once, before the tick's hits open new ones. The dead take none.
- **Damage:** `Health` sums each creature's losses and bleeding over a tick and applies them in id order. A loss that
  would take a creature past its killing threshold leaves it at its last-chance health, invulnerable for a while;
  other losses apply in full. Health stays between -0.01 and 1.
- **Reports:** each hit comes back as a `CreatureDamage`: the health it took, the stamina it costs (`stamina_share` of
  the power after armour, none for radiation; vitals spends it), the wound it opened and the creature's health after.
  Hits on objects that are not creatures are dropped.
- **Deaths:** each creature that went from alive to dead this step is a `CreatureDeath`, naming the attacker and weapon
  of its last hit. A creature set to zero health outside a hit (by a script) dies at the next step.

## Attributes

Each creature's attribute row ([xrf-game-attributes](../xrf-game-attributes/README.md)) adjusts its hits and rates:
effect modifiers change its immunities, radiation protection, health restore and wound healing rates. Stored radiation
harms the creature and decays by its `radiation_rate`; the tick's radiation hits add to it afterwards. Stored
satiety feeds or starves it.

## Damage model

`Health::get_damage_model` returns a `CreatureDamageModel`: everything that weighs one creature's hits right now (its
definition, rank factor, visual armour, worn armour, immunities and last-chance timer). Hits read nothing else. The
inspector panel and `game_read` `object` show it as `damageModel`, beside the wounds from `Health::get_wounds`.

## Checks

Run `cargo test --locked -p xrf-game-health` from the repository root.
