# xrf-game-definition-import

Writes the native game's definition files from a tree's X-Ray configs. The game reads definitions alone, so a tree made
for X-Ray is imported once, and from then on the files written are what is edited.

`DefinitionImport::read` takes the resolved `system.ltx` and gives the files as text, with a note for each thing it did
not carry over. `DefinitionImport::write` puts them in a directory, refusing to replace any already there unless forced.
`xrf-game import-definitions` runs both.

Each definition is written by the type the game reads it into, with
[xrf-game-definition](../xrf-game-definition/README.md)'s `DefinitionWriter`:

- An import writes every field the configs decide, at X-Ray's own default where a key is missing. The writer leaves out
  what stands at the game's default, so no import knows one, and a default changed in the game changes no imported value.
- A field the game does not read, or a value it does not take, stops the import, telling every such value of every
  file, with nothing written.
- A field that means the same as another where it is left out, such as a running speed equal to the walking one, is left
  out by the import.

## Items

Every section whose class makes an inventory item gives an `[item.<section>]`, templates included, in the file of its
sort: `items/ammo.ltx`, `artefacts.ltx`, `consumables.ltx`, `outfits.ltx`, `weapons.ltx` or `miscellaneous.ltx`. Its
class, weight and cost are always written:

- its slot is numbered from 1, where a section numbers from 0;
- what worn gear and artefacts give is read by the keys the item's class or slot reads in X-Ray, so a key the engine
  passes over is not written;
- `is_listed = false` marks a section the SDK's spawn list does not offer (no `$spawn`) and a weapon or ammo varying
  another section (`parent_section`);
- the picture is its own texture (`inv_icon`) and its cells on the sheet, unless `$inventory_icon` is off, with the
  light its model gives off (`trail_light_color`).

## Outfits and helmets

Every section of class `E_STLK` or `E_HLMET` gives an `[armor.<section>]` in `equipment/armor.ltx`:

- the bones of its `bones_koeff_protection` become a plate for each armour they share. A bone at the section's
  `default` is left out, and armour below 0 is none;
- `fire_wound_param_1` and `_2` become `piercing_bands`, written when both are given;
- its `*_protection` keys and the `*_immunity` keys of its `immunities_sect` lose their endings. A helmet
  with `use_condition` off gets no wear.

Noted: a key X-Ray requires and the section lacks, written as nothing, or as whole for a hit fraction or an immunity.

## Firearms and ammo

- `[weapon.<section>]` in `weapons/firearms.ltx`: how every section whose class is a rifle, pistol or shotgun fires,
  loads, wears and jams. Angles stay in degrees and rates in rounds a minute.
  - `fire_modes` become `single`, `automatic` (-1) or the shots of a burst.
  - `hit_power` lists the hardest difficulty first; an easier one is written only where it differs.
  - Down the sights (`zoom_cam_*`), only what differs from the hip is written.
  - Its addons are read as [xrf-weapon](../../../../crates/xrf-weapon/README.md) reads them: a status of 1 is written `is_built_in`, and
    one of 2 the items that fit, a scope for each section `scopes_sect` lists. Offsets become inventory cells.
  - Its sounds (`snd_*`) become layers, a section it names giving each `snd_<n>_layer`; lines ending in `_actor` go
    under `player`. A layer has one volume, so one whose sounds differ takes the first's, noted.
  - `hud_fov` and its modifier become degrees; `light_disabled` leaves the flash out.
- `[weapon_hud.<section>]` in `weapons/huds.ltx`: each section a firearm's `hud` names, once. Widescreen lines (`_16x9`)
  win. Only the `anm_*` motions the game plays are written, a weapon's motion of the hands' name left out.
- `[ammo.<section>]` in `weapons/ammo.ltx`: what each ammo section's round does to a shot.

Noted: a key X-Ray requires and the section lacks, written as nothing; ammo with no section, an addon that is no item
and a motion with no name, left out; a weapon with no hud section, which the game refuses until it is written; a weapon
of another class with ammo, such as a grenade launcher, which the game does not fire yet.

## Creatures

Every section whose class makes a creature gives a `[creature.<section>]` in `creatures/creatures.ltx`, naming what it
is made of:

- `[creature_health.<name>]` in `creatures/health.ltx`, for one that names an `immunities_sect` and whose condition
  section (`condition_sect`, else the section itself) holds `health_hit_part`: its condition, the bones of its `damage`
  section as a zone for each pair of scales they share, and a monster's hide. Hunger and the limp are the actor's alone.
- `[hit_immunities.<section>]` in `creatures/immunities.ltx`: each `immunities_sect` a creature names. Those that only
  visuals name stay in the configs, where the game still reads them.
- `[creature_body.<name>]` in `creatures/bodies.ltx`: the capsule of its first box (`ph_box0_center`, `ph_box0_size`),
  as wide as the box is narrow, and its mass.
- `[creature_perception.<name>]` in `creatures/perception.ltx`, for all but the actor: how it hears, as a monster where
  it holds `SoundThreshold` and as a stalker otherwise, and how much it remembers.
- `[creature_stagger.<name>]` in `creatures/staggers.ltx`, for one whose `critical_wound_threshold` is not below zero:
  the bones and motions of its `body_parts_section_id`, or a monster's of its `critical_wound_*` keys.
- `[creature_attack.<name>]` in `creatures/attacks.ltx`: the `stand_*` rows of its `attack_params` section, in the order
  of their names, and its leap where it has a `jump_delay`. When in its motion a strike lands is not carried over.
- `[creature_locomotion.<name>]` in `creatures/locomotion.ltx`: a stalker's `movement_speeds` section, or a monster's
  `Velocity_WalkFwdNormal`, `Velocity_RunFwdNormal` and `Accel_Calm`.

Creatures alike in all of a part share its definition. It is named after the `damage` section most of them have
(`m_boar_damage` gives `boar`). Where several would take that name, the one most creatures have gets it, and the others
are named after their first creature.

Milliseconds become seconds. Noted: a key X-Ray requires and the
section lacks, a section named but missing, and a box of no size.

## Food and medicine

Every section of class `S_FOOD` also gives, after its item:

- `[item.<section>.usage]`: its uses (`max_uses`, else `eat_portions_num`), whether it goes once spent
  (`remove_after_use`), its sound (`use_sound`) and the effects a use puts on, in order. 255 uses, which X-Ray never
  takes from, become `uses = unlimited`.
- `[effect.<section>]`: an instant effect of its `eat_*` changes and `wounds_heal_perc`.
- `[effect.<section>_<booster>]`: a lasting effect for each `boost_*` above 0, for `boost_time` seconds. Boosters of one
  kind share a stack group, so a new one replaces the last whatever item it came from. An immunity's booster lowers the
  factor hits are taken by; every other one raises its rate, weight or protection.

A dot in a section's name is written as an underscore, as a definition's name holds none.

Noted and not written: a slot below 0 other than -1; `eat_max_power` and `apply_time_sec`, which the game does not
model; a booster with no time to last; the use of a section that can never be used, or whose use would do nothing, such
as a template others inherit.

## Checks

Run `cargo test --locked -p xrf-game-definition-import` from the repository root. Its tests compare what is written, and
load it as the game does.
