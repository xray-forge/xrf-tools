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
zones.1.bones = bip01_head
zones.1.hit = 1.5
zones.1.wound = 0.3

[creature_health.boar.skin]
armor = 0.7
hit_fraction = 0.4

[hit_immunities.boar_immunities_normal]
fire_wound = 0.5
```

- `condition` holds the shares of a hit taken from health and stamina, the last chance, and the rates of bleeding, wound
  healing, health and radiation. `hunger` lets satiety change health, and `limp` makes a creature of low health limp.
  Only the actor has either in Call of Pripyat.
- `hit_scales` scales a hit by its bone's zone, else by the default. A zone over no bone and a bone in two zones are
  failures.
- `skin` is a hide that every bullet meets. Any field of it gives the creature one.
- `hit_immunities` multiplies the power of each kind of hit. A kind left out is taken whole.

Nothing harms a creature that names no health, such as a crow.

## Configs

`HealthConfigs` joins the definitions with what is still read from the tree's configs:

- **Stalker rank:** stalkers take hits scaled between `[ranks_properties]`'s novice and experienced factors
  (`RankImmunity`).
- **Visuals:** a stalker's visual can override its immunities (`[immunities]`) and give per-bone armour
  (`[bone_protection]`: each bone's `factor, armor`, `hit_fraction_npc` and `ap_scale`). The caller reads these from the
  visual's user data (`CreatureVisualConfig::read`).

## Overrides

`HealthOverrides` are values that the game sets for one creature, its player, in place of the creature's own: the
immunity to each kind of hit, the last chance, and a multiplier of every hit it takes. What is left out keeps the
creature's value. They stand over a visual's immunities too, and modifiers change an override as they would the
creature's own. The caller passes them to each view of health, so nothing of them is kept or saved here.

## Armour definitions

The protection of an outfit or helmet is an `armor` definition, which the entity of the item refers to.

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
- A plate gives its bones one armour. Every other bone has `bullets.default_armor`, by default 0. A plate over no bone
  and a bone under two plates are failures.
- `protection` is taken off every other kind of hit, and `wear` is the condition lost to a hit of power 1. A kind left
  out is 0, so armour without `wear` never wears.
- An outfit or helmet without armour gives a warning, and so does an entity with armour and any other item.

## Hits

A `Hit` (from [xrf-game-contract](../xrf-game-contract/README.md)) names the target, the attacker, the weapon, the bone,
the hit kind, the power and the armour piercing. Its power is reduced in this order:

1. by the stalker's rank;
2. for a bullet, by the hit bone's armour on a stalker, or by the hide on a monster (see below);
3. by the worn outfit, then the helmet;
4. for radiation, by radiation protection;
5. by the immunity to its kind, as modifiers change it;
6. by the damage taken that the game sets for the creature;
7. by the `health.hit` modifier hook (a script's `CBeforeHitAfterCalcs`).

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
- Against other kinds, the hit loses the protection times the condition: in full for strikes, wounds and explosions, and
  a tenth of it for the rest.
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

An online creature limps once its health falls below `limp.begin` or its stamina below `limping_power_begin`. It stops
once both are above their end thresholds (`limp.end`, `limping_power_end`), as X-Ray's single latch does. A limping
creature has a row in `HealthStores::limping`, and can walk but not run. Call `Health::limp` after the tick changed both
health and stamina.

## Applying health

- **Instant changes:** health applies the tick's `CreatureAttributeChange`s to `health` and `wounds`, and leaves other
  attributes to their owners. A living creature gains or loses that health along with the tick's damage, and each wound
  kind closes by its size at once, before the tick's hits open new ones. The dead take none.
- **Damage:** `Health` sums each creature's losses and bleeding over a tick and applies them in id order. A creature
  whose health is above its killing threshold survives a loss that would take it below 0: it is left at its last-chance
  health and takes no harm for a while. Other losses apply in full. Health stays between -0.01 and 1.
- **Reports:** each hit comes back as a `CreatureDamage`: the health it took, the stamina it costs (`stamina_share` of
  the power after armour, none for radiation; vitals spends it), the wound it opened and the creature's health after.
  Hits on objects that are not creatures are dropped.
- **Deaths:** each creature that went from alive to dead this step is a `CreatureDeath`, naming the attacker and weapon
  of its last hit, whatever took its health: as in X-Ray, one that bleeds out names who shot it. The hit is kept in
  `HealthStores::last_hits` until the creature dies or goes offline, however long ago it was. A creature set to zero
  health outside a hit (by a script) dies at the next step.

## Attributes

Each creature's attribute row ([xrf-game-attributes](../xrf-game-attributes/README.md)) adjusts its hits and rates:
effect modifiers change its immunities, radiation protection, health restore and wound healing rates. Stored radiation
harms the creature and decays by its `radiation_rate`; the tick's radiation hits add to it afterwards. Stored satiety
feeds or starves it.

## Damage model

`Health::get_damage_model` returns everything that weighs the hits on one creature now. The inspector panel and
`game_read` `object` show it as `damageModel`, beside the wounds from `Health::get_wounds`.

## Checks

Run `cargo test --locked -p xrf-game-health` from the repository root.
