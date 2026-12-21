# xrf-game-health

Every creature's health as hits and wounds change it, by X-Ray's single-player rules, run in the game loop so a replay
takes damage the same way.

## Configs

`HealthConfigs` are read once from the system config.

- **Creatures:** every section naming an `immunities_sect` whose condition section (`condition_sect`, else the section
  itself) holds `health_hit_part`. Each gives:
  - its condition (`CreatureCondition`): the shares of a hit taken from health and stamina, an optional last chance,
    and the rates of bleeding, wound healing, health regeneration and radiation decay;
  - for the actor class only, hunger (`CreatureHunger`): the hunger rate and critical satiety;
  - for the actor class only, the limp (`CreatureLimp`) from `limping_health_begin` and `limping_health_end`, or none
    when the section lacks either;
  - immunities to the eleven hit kinds (`HitImmunities`);
  - per-bone hit scales from its `damage` section (`BoneHitScales`), with the `default` line for unnamed bones;
  - for monsters, their hide (`SkinArmor`, from `protections_sect`).
- **Stalker rank:** stalkers take hits scaled between `[ranks_properties]`'s novice and experienced factors
  (`RankImmunity`).
- **Armour:** every section with `hit_fraction_actor` and `immunities_sect` is an outfit, or a helmet for class
  `E_HLMET` (`ArmorConfig`). It gives protection against each kind except bullets, per-bone armour from
  `bones_koeff_protection`, the share a stopped bullet keeps, and the immunities its condition wears by.
- **Visuals:** a stalker's visual can override its immunities (`[immunities]`) and give per-bone armour
  (`[bone_protection]`: each bone's `factor, armor`, `hit_fraction_npc` and `ap_scale`). The caller reads these from the
  visual's user data (`CreatureVisualConfig::read`).

Sections that share an immunities, damage or bone armour section share its reading.

## Hits

A `Hit` (from [xrf-game-contract](../xrf-game-contract/README.md)) names the target, the attacker, the weapon, the bone,
the hit kind, the power and the armour piercing. Its power is reduced in this order:

1. by the stalker's rank;
2. for a bullet, by the hit bone's armour on a stalker, or by the hide on a monster (see below);
3. by the worn outfit, then the helmet;
4. for radiation, by radiation protection;
5. by the immunity to its kind, as modifiers change it;
6. by the `health.hit` modifier hook (monolith's `CBeforeHitAfterCalcs`).

The health lost is that power times the condition's health share, and for burns and wounds also times the bone's hit
scale. Radiation takes no health; it adds its power as radiation instead. A wound, cut or explosion also opens a wound
of that power times the bone's wound scale.

**Bullets against armour:** a bullet whose piercing exceeds the armour keeps the share it passes by, divided by the AP
scale and held between the hit fraction and the full hit. A bullet that does not pierce keeps the hit fraction. On a
monster the same rule applies without the AP scale, never going below the hit fraction.

## Worn armour

`WornArmor` is the outfit and helmet a creature wears (named by the caller as `CreatureEquipment`), each at its item's
condition.

- Against bullets, a bone without armour takes the whole hit; otherwise the rule above applies, or
  `fire_wound_param_1` and `_2`'s formula when both are given.
- Against other kinds, protection drops with condition: by a tenth of it, except for strikes, wounds and explosions.
- Each piece wears by the power reaching it times its immunity to the hit kind, before the next hit. A helmet wears
  only when it uses condition.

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

An online creature whose health falls below `limping_health_begin` gets a row in `HealthStores::limping`. The row
stays until health rises above `limping_health_end`. While it exists, the game lets the creature walk but not run.

X-Ray keeps one limp latch for stamina and health and clears it once both are above their end thresholds. Here health
and stamina keep separate latches. The result differs in one case: an actor that started limping from one of them runs
again once that one recovers, even if the other is between its thresholds. In X-Ray that actor still limps.

## Applying health

- **Instant changes:** health applies the tick's `CreatureAttributeChange`s to `health` and `wounds`, and leaves other
  attributes to their owners. A living creature gains or loses that health along with the tick's damage, and each wound
  kind closes by its size at once, before the tick's hits open new ones. The dead take none.
- **Damage:** `Health` sums each creature's losses and bleeding over a tick and applies them in id order. A loss that
  would take a creature past its killing threshold leaves it at its last-chance health, invulnerable for a while;
  other losses apply in full. Health stays between -0.01 and 1.
- **Reports:** each hit comes back as a `CreatureDamage`: the health it took, the stamina it costs (`power_hit_part` of
  the power after armour, none for radiation; vitals spends it), the wound it opened and the creature's health after.
  Hits on objects that are not creatures are dropped.
- **Deaths:** each creature that went from alive to dead this step is a `CreatureDeath`, naming the attacker and weapon
  of its last hit. A creature set to zero health outside a hit (by a script) dies at the next step.

## Attributes

Each creature's attribute row ([xrf-game-attributes](../xrf-game-attributes/README.md)) adjusts its hits and rates:
effect modifiers change its immunities, radiation protection, health restore and wound healing rates. Stored radiation
harms the creature and decays by the section's `radiation_v`; the tick's radiation hits add to it afterwards. Stored
satiety feeds or starves it.

## Damage model

`Health::get_damage_model` returns a `CreatureDamageModel`: everything that weighs one creature's hits right now (its
section config, rank factor, visual armour, worn armour, immunities and last-chance timer). Hits read nothing else. The
inspector panel and `game_read` `object` show it as `damageModel`, beside the wounds from `Health::get_wounds`.

## Checks

Run `cargo test --locked -p xrf-game-health` from the repository root.
