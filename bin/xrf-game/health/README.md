# xrf-game-health

Every creature's health as hits take it in the game loop, by X-Ray's single-player rules, so a replay takes it alike.

- **Configs** (`HealthConfigs`) are read once from the system config: every section naming an `immunities_sect` whose
  condition section (`condition_sect`, else itself) holds `health_hit_part`. Each gives its condition
  (`CreatureCondition`: the share of a hit taken from health and the optional last chance), its immunities to the
  eleven hit kinds (`HitImmunities`), its bones' hit scales from its `damage` section (`BoneHitScales`, the `default`
  line for bones it does not name), and for a monster class its hide (`SkinArmor`, from `protections_sect`, else the
  default). Stalkers take hits by their rank between `[ranks_properties]`'s novice and experienced factors
  (`RankImmunity`). Sections sharing an immunities or damage section share its reading.
- **Visuals** (`CreatureVisualConfigs`) are what each creature's visual gives its hits, read by the caller from the
  visual's user data (`CreatureVisualConfig::read`): an `[immunities]` `immunities_sect` in place of the section's, and
  a `[bone_protection]` `bones_protection_sect` (`BoneProtections`: each bone's armour by its `factor, armor` line,
  `hit_fraction_npc` and `ap_scale`). Only stalkers read them.
- **Hits** (`CreatureHit`) name the target, the striking object, the struck bone, the kind (`HitKind`, a second wound
  taken as a wound), the power and the armour piercing. A hit's power is weighed by the stalker's rank; for a bullet
  on a stalker by the struck bone's armour (a piercing past it keeps the share it passes by over the AP scale, held
  between the hit fraction and whole; else the hit fraction), on a monster by its hide (a piercing past the armour
  keeps the share it passes by, never less than the hit fraction; else the hit fraction); by the immunity to its kind;
  then by the `health.hit` hook (`HealthHooks`). The health it takes is that power by the condition's share and, for burns and wounds, the struck bone's hit scale; radiation takes
  none.
- **Damage model** (`CreatureDamageModel`, `Health::get_damage_model`): what weighs one creature's hits now, as the
  take uses it: its section's config, a stalker's rank factor and visual armour, the immunities in force and the tick
  its last chance spares it until. Tools show it; the take reads nothing else.
- **Health** (`Health`) sums each creature's losses over a tick and applies them in id order: a loss that would take a
  creature above its killing threshold below zero leaves it at its last-chance health, unharmed for its invulnerable
  time, and any other is taken whole; health is held between -0.01 and 1 in the creature's registry row. Each hit
  is told back as a `CreatureDamage` with the health it took and the health its creature stands at. Hits on objects
  without a creature row or a creature section are dropped.
