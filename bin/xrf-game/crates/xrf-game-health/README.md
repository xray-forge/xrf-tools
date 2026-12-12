# xrf-game-health

Every creature's health as hits and wounds take it in the game loop, by X-Ray's single-player rules, so a replay
takes it alike.

- **Configs** (`HealthConfigs`) are read once from the system config: every section naming an `immunities_sect` whose
  condition section (`condition_sect`, else itself) holds `health_hit_part`. Each gives its condition
  (`CreatureCondition`: the shares of a hit taken from health and stamina, the optional last chance, the rates its
  wounds bleed and heal and its health returns at, the rate radiation leaves it and the health each unit of it takes,
  and, for the `S_ACTOR` class alone as X-Ray reads them, its hunger rate and critical satiety in `CreatureHunger`:
  stalker and monster sections hold those keys unused), its immunities to the eleven hit kinds (`HitImmunities`), its
  bones' hit scales from its `damage` section (`BoneHitScales`, the `default` line for bones it does not name), and
  for a monster class its hide (`SkinArmor`, from `protections_sect`, else the
  default). Stalkers take hits by their rank between `[ranks_properties]`'s novice and experienced factors
  (`RankImmunity`). Every section holding a `hit_fraction_actor` and an `immunities_sect` is an outfit or, of class
  `E_HLMET`, a helmet (`ArmorConfig`): a protection against each kind but bullets, its bones' armour from
  `bones_koeff_protection`, the share a stopped bullet keeps, and the immunities its condition wears by. Sections
  sharing an immunities, damage or bone armour section share its reading.
- **Visuals** (`CreatureVisualConfigs`) are what each creature's visual gives its hits, read by the caller from the
  visual's user data (`CreatureVisualConfig::read`): an `[immunities]` `immunities_sect` in place of the section's, and
  a `[bone_protection]` `bones_protection_sect` (`BoneProtections`: each bone's armour by its `factor, armor` line,
  `hit_fraction_npc` and `ap_scale`). Only stalkers read them.
- **Hits** (`xrf-game-combat`'s `Hit`) name the target, the striking object and weapon, the struck bone, the kind
  (`HitKind`, a second wound taken as a wound), the power and the armour piercing. A hit's power is weighed by the stalker's rank; for a bullet
  on a stalker by the struck bone's armour (a piercing past it keeps the share it passes by over the AP scale, held
  between the hit fraction and whole; else the hit fraction), on a monster by its hide (a piercing past the armour
  keeps the share it passes by, never less than the hit fraction; else the hit fraction); by the outfit, then the
  helmet, its creature wears; for radiation less the radiation protection its modifiers raise; by the immunity to its
  kind as its modifiers change it; then by `HealthHooks`' `after_hit_calcs` (`health.hit`, monolith's
  `CBeforeHitAfterCalcs`). The health it takes is that power by the condition's share and, for burns and wounds, the
  struck bone's hit scale; radiation takes none and brings its power as radiation instead. A wound, cut or explosion also opens a wound of
  that power by the bone's wound scale.
- **Armour** (`WornArmor`): the outfit and helmet a creature wears, which the caller names (`CreatureEquipment`), each
  at its item row's condition. A bullet meets the struck bone's armour by the condition: whole on a bone without, else
  stopped keeping the hit fraction or past it keeping the share it passes by over the AP scale, held between the hit
  fraction and whole (or by `fire_wound_param_1` and `_2`'s formula where both are given). Any other kind loses the
  protection by the condition, a tenth of it but for a strike, wound or explosion. Each wears by the power reaching it
  by its immunity to the kind (a helmet only when it uses condition), before the next hit meets it.
- **Wounds** (`CreatureWounds`, one `CreatureWound` a bone with a size a hit kind) open on living creatures only, each
  sized by a draw between half and one and a half, keyed by the game seed and tick. Each tick a living online creature
  bleeds its wounds' summed size by its bleeding factor (at most 10) by its bleeding rate, loses its radiation by its
  radiation health rate, regains its restore rate and what hunger gives (above the critical satiety in proportion to
  how far above, taken below it), and closes each kind of each wound by its healing rate, all over the tick's game
  time; a kind below the least size
  closes whole. Going offline forgets them.
- **Instant changes** (`CreatureAttributeChange`, `HealthContext::changes`): health takes the tick's to `health` and
  `wounds`, the attributes it keeps, and leaves the rest to their keepers. A living creature takes its health as a
  regain (or a loss) applied with the tick's losses (`ChangeHealth`), and each kind of each wound closes by its size at
  once (`ChangeBleeding`, `CWound::Incarnation`), before the tick's hits open theirs; the dead take none.
- **Damage model** (`CreatureDamageModel`, `Health::get_damage_model`): what weighs one creature's hits now, as the
  take uses it: its section's config, a stalker's rank factor and visual armour, the armour worn, the immunities in
  force and the tick
  its last chance spares it until; the take reads nothing else. Tools show it beside the open wounds
  `Health::get_wounds` gives.
- **Health** (`Health`) sums each creature's losses and bleeding over a tick and applies them in id order: a loss that
  would take a creature above its killing threshold below zero leaves it at its last-chance health, unharmed for its
  invulnerable time, and any other is taken whole; health is held between -0.01 and 1 in the creature's registry row.
  Each hit is told back as a `CreatureDamage` with the health it took, the stamina it costs (`power_hit_part` of its
  power after armour, none for radiation; vitals spends it), the wound it opened and the health its creature stands
  at. Hits on objects without a creature row or a creature section are dropped.
- **Deaths** (`CreatureDeath`): each creature a step takes from alive to dead, with the owner and weapon of the tick's
  last hit on it. A creature set to no health outside a hit (a script's setter) waits in `HealthStores`' `killed` and
  dies at the next step, as monolith's update kills a creature no longer alive.
- **Attributes** (`xrf-game-attributes`): each creature's attribute row changes its hits and rates. The modifiers its
  effects put on change its immunities, radiation protection, health restore and wound healing rates over the
  section's values; its stored radiation harms it and leaves by its section's `radiation_v` as modifiers change it, the
  tick's radiation hits added after, as `UpdateRadiation` harms by what it held as the tick began; its stored satiety
  feeds or starves it.
