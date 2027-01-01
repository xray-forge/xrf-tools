# xrf-game-xray-definition-import

Writes the native game's definition files from a tree's X-Ray configs, sounds and spawn. The game reads only definitions,
so a tree made for X-Ray is imported once, and the written files are edited from then on.

`XrayDefinitionImport::read_tree` takes the tree's config project, its resolved `system.ltx` and the bytes of its spawn
file, and returns the files as text and the levels' graphs, with a note for everything it did not import.
`DefinitionImportDirectory::write` writes them to a directory, and refuses to replace existing files unless forced.
`xrf-game import-xray-definitions` runs both. Models are not its part: for them the command also runs
[xrf-model-xray-import](../../../../crates/xrf-model-xray-import/README.md).

`XraySectionCheck::run` tells which sections of the configs a tree's definitions leave out: those without an entity, and
the items and creatures whose entity names none. `xrf-game validate-configs` runs it, never a game.

Each definition is written with the type the game reads it into, by the `DefinitionWriter` of
[xrf-game-definition](../xrf-game-definition/README.md):

- Every key of a section it opens is imported or noted. A number or a switch that is written wrong is imported as X-Ray
  reads it, with a note. The last notes list, for each section, the keys that nothing read, each once, at the first
  section that has it, with the number of sections. Left out of them are the SDK's own keys (`$`), those that attach
  X-Ray's own code (`cform`, `script_binding`, `scheduled`, `ef_*`), and those the game reads of the configs itself,
  such as the actor's walking speeds.
- An import writes every field the configs decide, at X-Ray's own default where a key is missing. The writer leaves out
  values equal to the game's default, so the import code contains no game defaults.
- A field the game does not read, or a value it does not accept, stops the import. It reports every such value of every
  file and writes nothing.
- The files are then loaded as the game loads them, and `XrayDefinitionImport::issues` holds what it finds. They are
  written even so, since what the configs lack, such as a weapon's hud, can only be mended by hand.
- The import leaves out a field that defaults to another field with the same value, such as a running speed equal to the
  walking one.

## Items

Every section whose class makes an inventory item gives an `[item.<section>]`, templates included, in the file of its
group: `items/ammo.ltx`, `artefacts.ltx`, `consumables.ltx`, `outfits.ltx`, `weapons.ltx` or `miscellaneous.ltx`. Its
type, weight and cost are always written:

- its `type` comes from the class. A class the game treats in no way of its own, such as a PDA's, a torch's or a
  document's, gives `miscellaneous`;
- its slot becomes an equip type ([below](#slots));
- the effects of worn gear and artefacts come from the keys X-Ray reads for the item's class or slot, so a key the
  engine ignores is not written. The weight and each `*_restore_speed` become `gear.modifiers`, those of 0 left out. A
  helmet's and a backpack's rates count here, though X-Ray reads them and applies none;
- what an artefact takes off hits (`hit_absorbation_sect`) becomes a modifier of `protection_<type>` for each type.
  Shadow of Chernobyl writes what is left of 1 instead, and the materials of `gamemtl.xr` tell its trees apart, as for
  X-Ray. Without that file the later games' form is taken, with a note;
- `is_listed = false` marks a section missing from the SDK's spawn list (no `$spawn`) and a weapon or ammo that is a
  variant of another section (`parent_section`);
- the picture is its own texture (`inv_icon`) and its cells on the sheet, unless `$inventory_icon` is off, with the
  light of its model (`trail_light_color`).

## Slots

X-Ray numbers its slots in code, and an item names one. The slots that the tree's items fit, and the belt, become
`equipment/slots.ltx`: a `[slot.<name>]` and the `[equip_type.<name>]` of its items for each, with the slots of the
actor and of stalkers in their inventories:

- a slot fills from its own equip type when some item of it goes to its slot when taken (`default_to_ruck` off). An item
  that would not is noted, as the slot decides for all. Shadow of Chernobyl fills every slot whatever the items say;
- `slot_active_N` and `slot_persistent_N` of `[inventory]` become `is_drawn` and `is_kept_on_drop`. The tree has the
  slots up to the first missing `slot_persistent_N`. A missing `slot_active_N` is off, but in Shadow of Chernobyl, whose
  code says which slots go in hand. Each drawn slot from 1 to 6 gets an `[input_action.wpn_N]` that draws it;
- the grenades' slot `is_refilled`, as X-Ray puts the next grenade there after a throw;
- in Call of Pripyat, and in a tree of no known game, pistols and rifles go into each other's slots, as its inventory
  window allows;
- the belt has no place of its own, and an outfit `grants` it `artefact_count`, 5 at most. Shadow of Chernobyl's has
  `max_belt` places whatever is worn;
- an outfit with `helmet_avaliable` or `backpack_avaliable` off `closes` that slot;
- only a helmet fits the helmet's slot, as other items that name it, such as a flare, are never worn;
- the slot of the PDA, where notes and keys go too, and those of the artefact and of scripted animations are not
  written, nor are slots that a mod numbers past them, so their items are kept in the pack, with a note for each slot;
- a stalker has every slot but the outfit's and the belt. A monster has none.

## Attachments

In X-Ray each gun lists the scopes, silencer and launcher that it takes, read here as
[xrf-weapon](../../../../crates/xrf-weapon/README.md) reads them. In the definitions an item says what it is and a gun
what it has a place for. So all guns that take the same items share one `[slot.<name>_mount]` and `[equip_type.<name>]`
in `equipment/mounts.ltx`, named after the first of those items without its `wpn_addon_`, and numbered where the name is
taken, by another of them or by an equip type of the creatures' slots:

- the gun's `[item.<section>]` has one place in each such slot, and a mount that shows the part of its model for the
  kind (`wpn_scope`, `wpn_silencer`, `wpn_launcher`) while the slot is filled, with the picture's offset in inventory
  cells;
- a kind that does not fit (a status of 0) has its part in `hidden_nodes`, and one that is built in (1) is shown as the
  rest of the gun, with no slot;
- `modular_attachments` keeps the scope's part hidden, and swaps `wpn_scoped_hide` for `wpn_scoped_unhide`.

A silencer gets a `[weapon_attachment.<section>]` that suppresses, in `weapons/attachments.ltx`, and what it scales in
its item's `gear.modifiers`: `bullet_hit_power_k`, `bullet_hit_impulse_k`, `bullet_speed_k`, `fire_dispersion_base_k`,
`cam_dispersion_k` and `cam_dispersion_inc_k`, held to X-Ray's limits. A gun that takes a silencer or has one built in
gets the muzzle effects of its `silencer_` keys as `suppressed_muzzle`, and `snd_silncer_shot` as the sound of a
suppressed shot. Without that sound X-Ray changes neither, so its ordinary effects are written there. With a silencer
built in, the gun `is_suppressed`, and nothing scales its numbers, as in X-Ray.

A scope gets a `[weapon_attachment.<section>]` with its `sight`, and a gun that aims has one of its own, for its open
sights or the scope built in:

- `scope_zoom_factor`, an angle of view in X-Ray's units, becomes the magnification that it gives X-Ray's default view;
- `scope_dynamic_zoom` becomes a `zoom` down to the least that X-Ray takes, in its three steps.

A launcher that fits under a barrel (`grenade_launcher_status` of 2) gets a `[weapon_attachment.<section>]` whose
`secondary` is a `[weapon.<section>]` of its own:

- X-Ray keeps what it fires with on the gun, so the rounds (`grenade_class`), the flame, the rate, the recoil and the
  sounds are those of the first gun that takes it, and the speed its own `grenade_vel`; a gun that differs is noted;
- a gun whose launcher sounds differ writes them in `fitted_secondary.sounds`, and every gun that takes one names its
  two huds in `fitted_secondary`;
- one that is built in (1) is a `[weapon.<gun>_launcher]` that the gun names as its `secondary`, with a number after
  its name when an item has that one;
- the node `grenade` of the model shows only while the launcher is loaded.

Not imported, and not noted: `scope_texture`, the picture that X-Ray lays over the whole view, `scope_nightvision` and
`scope_alive_detector`.

Noted: a missing key, for which no attachment is written, an addon that is not an item, left out, and a gun that draws
the items of one kind at different places of its picture, as only the first one's place is written.

## Grenades and bolts

A grenade or a bolt that flies (`destroy_time` above 0) gets a `[weapon.<section>]` in `weapons/throwables.ltx` beside
its projectile, and a `[weapon_hud.<name>]` of its `hud`:

- `force_const` is the `throw.speed`, and `force_min`, `force_max` and `force_grow_speed` make its `charge`, whose
  `time` is what the speed takes to grow;
- a bolt `is_unlimited`, and `snd_checkout` is `sounds.throw_start`;
- one without a hud section or a `force_const` is noted and stays an item that nobody throws, and a speed that does not
  grow is noted and gives no `charge`.

## Knives

Every section of class `WP_KNIFE` gives a `[weapon.<section>]` in `weapons/melee.ltx` with a `strike`, and one with a
`hit_power_2` a `[weapon.<section>_stab]` as its `secondary`, with a number after its name when an item has that one:

- X-Ray fires a short bullet at each creature in a sphere ahead of the eye (`splash<n>_direction`, `spash<n>_dist` and
  `spash<n>_radius`). The `reach` is the distance to the sphere's far side and the angles that hold it, rounded to a
  thousandth of a radian. A knife without these keys strikes once, straight ahead over its `fire_distance`;
- `splash1_hits_count` over `splash1_pervictim_hcount` is the `max_targets` of the first strike and
  `splash_hit_divide_factor` its `next_target_share`. The second gives all of its `splash2_hits_count` to one target, as
  one hit of their power and impulse together;
- `hit_type` names the [damage type](#damage-types), and `snd_shoot` is the sound of both strikes;
- its hud has `anm_attack` and `anm_attack2` as `strike` and `secondary_strike`, and `anm_attack_end`, or `anm_attack_e`
  as some configs write it, as `strike_end`.
- its ammo, bullets, recoil, wear and jams are left out, since a strike has none.

## Outfits and helmets

Every section of class `E_STLK` or `E_HLMET` gives an `[armor.<section>]` in `equipment/armor.ltx`:

- the bones of its `bones_koeff_protection` become a plate for each armour they share, by [zone](#body-zones) where they
  fill one. A bone at the section's `default` is left out, and armour below 0 counts as none;
- `fire_wound_param_1` and `_2` become `piercing_bands`, written when both are given;
- its `*_protection` keys and the `*_immunity` keys of its `immunities_sect` go under the names of their
  [damage types](#damage-types), but those of 0. A helmet with `use_condition` off gets no wear.

Noted: a missing key that X-Ray requires, written as nothing, or as 1 for a hit fraction or an immunity.

## Firearms and ammo

- `[weapon.<section>]` in `weapons/firearms.ltx`: how every section whose class is a rifle, pistol, shotgun or launcher
  fires, loads, wears and jams, as its `gun`. Angles stay in degrees and rates in rounds a minute.
  - `fire_modes` become `single`, `automatic` (-1) or the shots of a burst.
  - X-Ray's class decides the rest in code, so the import writes it. A pistol, a sniper rifle, a double barrel and a
    shotgun of class `WP_SHOTG` fire once a pull, whatever their `fire_modes`, with a note where they name more, and so
    does a launcher. Any other firearm without `fire_modes` is automatic. Only a shotgun, a double barrel or an RG-6
    loads one round at a time (`tri_state_reload`).
  - A launcher (`WP_RG6`, `WP_RPG7`) has a `launch` of its `launch_speed` in place of a `bullet`. The RG-6 is raised for
    the drop of its grenade while it is aimed. The RPG-7 magnifies by `max_zoom_factor`, and its item shows the node
    `grenade` only while it is loaded.
  - `hit_power` lists a value for each difficulty, the hardest first, of which that one is written, with a note where
    they differ.
  - Down the sights (`zoom_cam_*`), only what differs from the hip is written.
  - Its sounds (`snd_*`) become [definitions of sounds](#sounds), where a section it names gives each layer
    (`snd_<n>_layer`); lines ending in `_actor` go under `player`. A layer has one volume, so a layer whose lines differ
    takes the first one's, with a note.
  - `hud_fov` and its modifier become degrees; `light_disabled` leaves the flash out.
- `[weapon_hud.<section>]` in `weapons/huds.ltx`: each section a firearm's `hud` names, once. Widescreen lines (`_16x9`)
  win. Only the `anm_*` motions the game plays are written, without a weapon's motion named like the hands' one. A
  weapon whose `.ogf` has no such motion gets `item_motion = idle`, which X-Ray plays then. Those of an empty weapon
  (`_empty`, a double barrel's `_0`) go in `empty_motions`, and those of the last round (`anm_shot_l`, a double
  barrel's `_1`) in `last_round_motions`. Noted: a model whose motions do not all read, which gets no `idle`.
  - X-Ray keeps three looks of a gun with a launcher in one section, by the ending of the key. The import writes a hud
    for each: `<section>`, `<section>_with_launcher` (`_w_gl`) and `<section>_launcher` (`_g`, with the
    `gl_hud_offset_*` and the second fire point). A gun that always has its launcher gets no bare one.
- `[ammo.<section>]` in `weapons/ammo.ltx`: the effect of each ammo section's round on a shot, whose bullets deal
  `bullet` damage. A round with a `fake_grenade_name`, or one that a launcher with a `rocket_class` takes, launches that
  projectile instead.
- `[explosion.<section>]` in `weapons/explosions.ltx`: the explosion of each entity with a blast (`blast_r` above 0) or
  fragments (`frags` above 0), unlike a smoke grenade. A part without a hit type that X-Ray knows is noted and left out,
  as are fragments without a speed or range. They pierce at 1, as X-Ray's code gives them. `explode_particles`,
  `snd_explode` and the `light_` keys give its particles, sound and light. A light without a range or time is noted and
  left out.
- `[projectile.<section>]` in `weapons/projectiles.ltx`: the flight of each grenade and bolt, with a fuse of its
  `destroy_time`, and a `detonation_power` of its `detonation_threshold_hit`. One without a `destroy_time` is noted and
  left out. Radius, bounciness, friction and spin are the same for all, as X-Ray keeps them in physics shells, materials
  and code. No blast in X-Ray's configs is as strong as the threshold they give, 200, so none sets a grenade off there.
  A launched one (class `G_FAKE` or `G_RPG7`) has its section's `visual`, points along its flight, and explodes on
  contact or after its `force_explode_time`. Its engine's impulses become accelerations by the 7 kg that X-Ray's code
  gives each. `fly_particles` and `snd_fly_sound` give the trail of its flight and `engine_particles` that of its
  engine, 1 m behind it as in X-Ray's code. With `lights_enabled`, the `trail_light_` keys give the light: of the
  engine's trail, since X-Ray puts it out with the engine, or of the flight's where there is no engine. A light without
  a whole colour or a range is noted and left out.

Noted:

- a missing key that X-Ray requires, written as nothing;
- ammo without a section and a motion without a name, both left out;
- a weapon without a hud section, which the game refuses until one is written;
- a round or a launcher that names no projectile, and an engine without a time or an impulse;
- a weapon of another class with ammo, which the game does not fire;
- a knife without a hud section, which stays an item that nobody holds.

## Creatures

Every section whose class makes a creature gives a `[creature.<section>]` in `creatures/creatures.ltx`. Its `type` comes
from the class: `actor`, `stalker`, `monster`, `phantom`, or `critter` for a crow. X-Ray's own trader class (`AI_TRD_S`)
gives none and is noted, so make such a section a stalker. Its `species` is the section's own. The definition refers to
its parts, and its entity to its inventory and loadout:

- `[creature_health.<name>]` in `creatures/health.ltx`, for one that names an `immunities_sect` and whose condition
  section (`condition_sect`, else the section itself) holds `health_hit_part`: its condition, the bones of its `damage`
  section as a group for each pair of scales they share, and a monster's hide. Hunger and the limp are the actor's
  alone.
- `[hit_immunities.<section>]` in `creatures/immunities.ltx`: each `immunities_sect` a creature or a [visual](#visuals)
  names. The actor names none when the [difficulty](#difficulty) gives its immunities.
- `[creature_body.<name>]` in `creatures/bodies.ltx`: the capsule of its first box (`ph_box0_center`, `ph_box0_size`),
  as wide as the box is narrow, and its mass. A hard landing deals `impact`, and `radiation` on burning ground.
- `[creature_perception.<name>]` in `creatures/perception.ltx`, for all but the actor: its hearing, a monster's when it
  has `SoundThreshold` and a stalker's otherwise, and its memory limits.
- `[creature_stagger.<name>]` in `creatures/staggers.ltx`, for one whose `critical_wound_threshold` is not below zero:
  the bones, by [zone](#body-zones), and motions of its `body_parts_section_id`, or a monster's of its
  `critical_wound_*` keys.
- `[creature_attack.<name>]` in `creatures/attacks.ltx`: the `stand_*` rows of its `attack_params` section, in the order
  of their names, and its leap when it has a `jump_delay`. Every strike deals `cut`. The moment in a motion at which it
  lands is not imported.
- `[creature_locomotion.<name>]` in `creatures/locomotion.ltx`: a stalker's `movement_speeds` section, or a monster's
  `Velocity_WalkFwdNormal`, `Velocity_RunFwdNormal` and `Accel_Calm`.
- `[creature_inventory.<name>]` in `creatures/inventories.ltx`: the actor's and a stalker's rules from X-Ray's code,
  with the weight of `inv_max_weight`, else of `[inventory]`. A monster gets one only where it may be made with an item.
- `[loadout.<name>]` in `creatures/loadouts.ltx`: a monster's `Spawn_Inventory_Item_Section`, where its
  `Spawn_Inventory_Item_Probability` is above 0. Call of Pripyat's are all 0, so it has none.

Creatures with an equal part share its definition, named after the `damage` section most of them have (`m_boar_damage`
gives `boar`). When several would take one name, the one with the most creatures gets it, and the others are named after
their first creature.

Milliseconds become seconds. Noted: a missing key that X-Ray requires, a missing section that is referred to, and a box
of no size.

## Entities

What an object's class says to X-Ray, and the `custom_data` and `story_id` of its section, give an `[entity.<section>]`,
in the file of its group: `entities/creatures.ltx`, `items.ltx`, `projectiles.ltx`, `props.ltx`, `squads.ltx` or
`zones.ltx`, the last with every place, such as a smart terrain, a cover or a ladder:

- `is_solid` for the classes with a physics shell, and for inventory boxes;
- `is_inventory_box` for inventory boxes;
- `is_smart_terrain` for smart terrains;
- `alife.switching` for zones, covers, smart terrains, level changers, breakables and ladders, which stay online, and
  for squads, which switch with their members;
- `alife.schedule` for stalkers, monsters, smart terrains and squads, which are updated offline;

- `item`, `weapon`, `ammo`, `armor`, `explosion`, `projectile`, `creature`, `inventory` and `loadout`, each naming the
  definition that the section gave;
- `faction` for squads, whose members' own may differ. X-Ray's scripts count every `faction` that begins with `monster_`
  as `monster`, and so does the import.

Every section with a known class gets one, even an empty one, since only an entity can be placed or made. The keys of
these sections that nothing reads are not noted.

## Food and medicine

Every section of class `S_FOOD` also gives, after its item:

- `[item.<section>.usage]`: its uses (`max_uses`, else `eat_portions_num`), whether it is removed when used up
  (`remove_after_use`), its sound (`use_sound`) and the effects of a use, in order. 255 uses, which X-Ray never counts
  down, become `uses = unlimited`.
- `[effect.<section>]`: an instant effect of its `eat_*` changes and `wounds_heal_perc`.
- `[effect.<section>_<booster>]`: a lasting effect for each `boost_*` above 0, for `boost_time` seconds. Boosters of one
  kind share a stack group, so a new one replaces the last, even from another item. A booster of an immunity lowers the
  factor on hits; every other one raises its rate, weight or protection.

A dot in a section's name is written as an underscore, and a capital in lower case, wherever a config spells the name.

Noted and not written: a slot below 0 other than -1; `eat_max_power` and `apply_time_sec`, which the game does not
model; a booster without a duration; the use of a section that can never be used or has no effect, such as a template
that others inherit.

## Loot counts

`managers\drop_manager.ltx` gives `items/loot_counts.ltx`. Its `[item_count_1]`, for the difficulty `stalker`, becomes
`[loot_counts.default]`; `[item_count_0]`, `_2` and `_3` become `novice`, `veteran` and `master`, which list only what
they count otherwise. An item that one of them does not count is written with 0, as is every item when its section is
missing. The other sections of the file are not imported, as the game reads them of the config.

A missing section is noted. What is no item is noted once and left out. A count that is neither one whole number nor two
is noted, and none drop. A file that does not read stops the import.

## Damage types

X-Ray's hit types have their rules in its code, so every tree gets the same `game/damage_types.ltx`: `burn`, `shock`,
`chemical`, `radiation`, `psychic`, `cut`, `bullet`, `impact` and `explosion`. `HitType` lists the hit type that each
is, and `DamageTypeImport` tells why three of X-Ray's have none. Immunities, armour, difficulties and boosters name
these types, and so does what deals damage.

## Factions and species

X-Ray judges two people by their communities and every other pair by monster communities. They become the factions of
`game/factions.ltx` and the species of `game/species.ltx`, each after the `[relation_scale.<kind>]` of its levels, in
the form of [xrf-game-relations](../xrf-game-relations/README.md):

- a `[faction.<name>]` for each name of `communities` in `[game_relations]`, and its row of `[communities_relations]`.
  The level `neutral` begins at `attitude_neutal_threshold`, `friend` at `attitude_friend_threshold`, and `enemy` is
  below;
- a `[species.<name>]` for each name of `communities` in `[monster_communities]`, and its row of `[monster_relations]`.
  The levels are those of X-Ray's code: `worst_enemy`, `enemy` from -1, `neutral` from 0 and `friend` from 1;
- `others` and `from_others` stand in for the number that most of a row or a column has, wherever that makes the file
  shorter. Every other number but 0 is a line of `regards`, and so is a 0 that they would hide.

Once the files are loaded as the game loads them, the import asks the game for every relation. It stops at a number
other than the one it read of the configs, and writes nothing.

Noted: a row that has not a number for each name, read as X-Ray reads it, by place and with 0 for what is missing; a
missing row, imported as 0 where X-Ray refuses the whole table; a name that no definition can have or that is there
twice, left out; a missing level, which the game refuses until one is written; a number between species that X-Ray has
no level for; and each section of relations by rank, by reputation, of sympathy or of what deeds change that has a
number other than 0, as no definition has them yet.

Not imported, and not noted: the number of each name's team. A faction that differs little from another, such as the
player's own in Clear Sky, is written whole, without `derives_from`.

## Body zones

X-Ray has no zones, but its armour and critical wounds of humans list the same few groups of bones many times. So every
tree gets the same `game/body_zones.ltx`: `head`, `body`, `torso`, `hands`, and each arm and leg. `body` is every bone
that suits cover, so it holds the bones of the torso and the limbs too.

A group of bones is written as the largest zones it fills whole, with the rest by name, so it covers the bones it did. A
monster's bones, and those of hit scales, stay listed.

## Visuals

A model's user data (`LL_UserData`) may name what protects the stalkers that wear it (`CAI_Stalker::net_Spawn`). The
import reads it from every `.ogf` in the meshes directory, with its includes resolved from `configs`, and writes
`creatures/visuals.ltx`:

- `[creature_visual.<visual>]` for a model whose `[immunities]` or `[bone_protection]` names a section that exists,
  named after its path, with a dot between directories;
- `[armor.<section>]` for each `bones_protection_sect`: `hit_fraction_npc`, 0.1 without one, `ap_scale` and the armour
  of its bones.

Noted are a section that is missing, a model that does not read, and one that takes another's name. An `[immunities]`
without `immunities_sect` belongs to a prop or a car, which holds the values itself, and is not imported. A model that
only one level holds, beside its geometry, is not read.

## Difficulty

X-Ray has one difficulty of four fixed levels. They become the presets `novice`, `stalker`, `veteran` and `master` of
`[difficulty.gameplay]`, in `game/difficulties.ltx`, with `stalker` the default. A preset takes what the tree has of:

- the loot counts of its name, or the default ones where none were written;
- the player's immunities, from `[actor_immunities_gd_<preset>]`, in place of the actor's `immunities_sect`;
- the player's last chance, from `[actor_thd_gd_<preset>]`, where 0 or no section spares nobody.

A tree that lacks the immunities of any preset gives them to none, and the import notes the missing ones. A tree with
none of the three gives no difficulty. No preset sets `damage_dealt` or `damage_taken`: X-Ray scales no damage as a
whole, only the `hit_power` of a weapon, which is imported as one value. Another difficulty may therefore set them.

## Levels

Every level of the spawn's graph gives a `[level.<name>]` in `levels/<level>.ltx`, and its part of the graph in
`levels/<level>.graph`, which the game reads and nobody edits:

- `offset`, the place of the level's origin in X-Ray's game space;
- a link for every edge that leaves the level, by the positions of the two vertices it joins, with its length;
- the graph holds the level's vertices in the file's order, with their positions, terrain kinds and the edges that stay
  on the level.

X-Ray's cross tables, which map the nodes of a level to vertices, and the nodes under vertices are not imported: the
game finds the ground and the vertex by position. A vertex off its level's offset in the game space is put back on it,
with a note. A graph that contradicts itself, or that the game would refuse, stops the import.

## Placements

Every object that the spawn places gives a `[placement.<level>.<name>]` in `placements/<level>.ltx`, in the order of the
names. One that is needed only while its level is played gives its own in `levels/<level>/placements.ltx`: a ladder, a
volume, a cover, a door, a lamp or any other prop. The first file keeps items, boxes of items, creatures and smart
terrains, which offline life needs, and whatever has a story id, by which scripts find it from every level. A placement
says only what its entity does not:

- its position, its rotation in degrees, and the story id in the `[story_object]` section of its custom data;
- `switching`, where the packet's flags hold it to another than its entity's;
- `visual`, unless the section of an item or a creature has the same one. A lamp that X-Ray does not spawn with its R2
  renderer gets none;
- `item`: a condition below new, the rounds of a box that is not full or of a loaded weapon, and the attachments
  `fitted` to it, by the first item of the kind that fits. A weapon's come from its update packet, as X-Ray reads them;
- `character`: an actor's or a stalker's profile that its section does not name, and its own character, rank or
  reputation. Its `faction` is the spawn's `community_index`, a place in `communities`, where there is one;
- `light`, for a lamp that X-Ray lights with its R2 renderer: a broken one and a signal rocket, which a script lights,
  get none. The `shadow` and `ambient_shadow` of its section replace its own. Without a visual it names no bone;
- `ladder` and `volume`, from its shapes: whole sides, and a turn in degrees. A smart cover's shape gives no volume;
- its custom data as a list of lines, without comments.

The spawn's graph vertices, level vertices and numeric ids are not imported, as the game finds the ground and the vertex
by position.

Noted and left out: an object on no level, without an entity, held by another, that a new game's script removes
(`[remove_objects]` of `plugins/new_game_setup.ltx`) or replaces with another item (`[replace_items]` of
`items/settings/dynamic_item_spawn.ltx`), that does not read, with a value that the game refuses, or with a name that
another has or that is a part of a placement; custom data with a quote or that does not parse; a shape with no inside; a
ladder without a run and a width. So one odd object never stops an import.

Either of those two files stops the import when it does not read: the objects it names would otherwise stay for good.

Noted alone: a lamp whose light the game could not draw, as one of no range; a skewed box, with how far a corner moves;
a smart terrain or a volume whose name changes, since squads and rules find one by it; more rounds than a box or a
magazine holds; a box that is closed or takes nothing; a creature hurt or dead; ammo that runs out where it does not
here, or the other way round; ammo of a weapon that is not its first type.

Not imported, and not noted: money, whether a body can be searched, the upgrades of an item, an addon that a weapon has
no place for or has built in, and where a level changer leads.

An object of a spawn never reads the custom data file of its section, so one with nothing of its own gets
`custom_data = "[none]"` where the entity names a file.

The definitions place one world. An import of another spawn leaves the files of levels it does not write, and says so,
since they may be written by hand.

## Patrols

Every patrol path of the spawn gives a `[patrol.<level>.<name>]` in `levels/<level>/patrols.ltx`, which the game reads
with the level:

- each point's position, and its links by the numbers of the points, counted from 1. Weights are written only for a
  point whose links are not all alike;
- a point's name where it does more than number it, as `wp00|a=guard`, and its flags as the numbers of the bits set.

The level is the one of the points that stand on the ground. A spawn does not say on which level a patrol lies that has
none, such as the path of a helicopter. It goes to the level of every other patrol whose name starts with the same word,
as `zat_`, with a note, and is left out when there is no such level.

Noted and left out: a patrol with points on two levels, with a weight below 0, or with a name that another of the level
has; a link that leads to its own point. A name that a definition spells otherwise is noted, since squads and scripts
find a patrol by it.

## Info portions

Every info portion of the XML files that `[info_portions]` lists gives a `[fact.<id>]` in `story/facts.ltx`: a boolean,
false until something sets it. An info portion that a tree gives without declaring it gets no fact.

Noted: an id that is no definition's name, or that a condition could not read, such as `6`, left out; the info portions
that giving one takes away (`<disable>`) and the dialogs it opens (`<dialog>`), which setting a fact does not do; a
listed file that is missing or does not read.

## Sounds

Each sound that a weapon or an item plays becomes a `[sound.<name>]` in `sounds/named/`, a file for each directory right
under `sounds`:

- Its name is the path of its first recording under `sounds`, with dots. What plays the same recordings alike shares one
  sound.
- It names each file that X-Ray's name plays in our game, a `.wav` or else a `.flac` where the tree has one. Either has
  the settings of the `.ogg` beside it, or the defaults.
- The settings are those in the comments of the recordings, and a layer's `volume` is also multiplied by the section's.
  The first layer has no name, and any other is named after its directory.
- Walls muffle every layer of the sounds of weapons, grenades and explosions, which X-Ray plays by types of its own. The
  `use_sound` of a consumable and the `snd_fly_sound` of a rocket take this from their recording, and pass walls where
  its type is ambient.
- `noise_distance` is the farthest of the recordings, each times the section's volume where that is below 1. X-Ray's
  creatures also hear such a sound fainter within that distance, and ours do not.
- A layer has one set of settings, those of the first of its recordings. A note names each recording with others.
- A recording that the tree does not have is noted and named still, and the next one counts as the first. A sound with
  no other has the defaults.

The settings in the comments of the tree's `.ogg` files become presets and rules in `sounds/`, a file for each directory
right under `sounds`. [xrf-sound-xray-import](../../../../crates/xrf-sound-xray-import/README.md) makes them, and stops the
import when they would give a sound other settings than its own. The sounds stay where they are.

Noted: a sound that does not read, left out; one without a comment, which has the defaults; how many sounds have each type
for the AI, which no setting holds.

The game reads every file in `sounds/`, so any that is there already would count beside the new ones. The import then
writes nothing, and with `--force` it removes each that has a rule or a preset, those written by hand too. A file of
`sound` definitions alone stays, as others may name them, unless the import writes one at its path. Where a file that
stays does not read beside the new ones, nothing is written, and the error names each failure. A tree without sounds
leaves them all.

## Checks

Run `cargo test --locked -p xrf-game-xray-definition-import` from the repository root. The tests compare the written
files and load them as the game does.
