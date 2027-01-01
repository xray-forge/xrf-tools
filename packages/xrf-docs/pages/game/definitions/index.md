# Definitions

What the game is made of is written in `.ltx` files, anywhere under a tree's `definitions` directory. These pages list
every kind of definition the game reads and every field of each. [LTX files](/start/ltx-files) explains how the files
are written: lists, records, dots, quotes, and how to change a definition of another file.

## Writing one

```ltx
[entity.my_vest]
item = my_vest
armor = my_vest

[item.my_vest]
type = outfit
category = outfits_light
equip_types = outfit
weight = 5
cost = 3000

[armor.my_vest]
bullets.hit_fraction = 0.5
bullets.plates.1 = { bones = [bip01_spine, bip01_spine1], armor = 0.3 }

[armor.my_vest.protection]
burn = 0.1
```

- Everything a level places or play makes is an `entity`: a vest, a stalker, a door, a smart terrain or a squad. An
  entity names the definitions that say what it is: its `item`, its `armor`, `weapon` or `ammo`, or its `creature`, and
  the `inventory` and `loadout` it carries. Several entities may name the same one.
- Loadouts, spawns, scripts and the console name an entity, never its item or creature.
- A `level` is one of the levels that make the game's world, as `[level.zaton]`. Its `links` lead to others, for the
  creatures that travel while you are far:
  `links.1 = { position = [150, 0, 180], level = jupiter, arrival = [-54, 3, 195], distance = 205 }`. Beside its file
  stands its built graph, `definitions/levels/zaton.graph`, which `import-xray-definitions` writes and nobody edits.
- A `placement` puts an item, a box of items, a prop or a volume in a level of every new game. Its name is the
  level's and one of its own: `[placement.zaton.old_camp]`. A rule then asks `in_volume(actor, old_camp)`. A lamp is a
  prop whose placement has a `light`, which moves with it: `light = { color = [1, 0.5, 0.1], range = 6 }`.
- A `patrol` lays a path in a level, and is named the same way: `[patrol.zaton.camp_walk]`. Squads start on its first
  point, and `action walk_patrol` in the console sends a creature along it. Its points are numbered from 1, and each
  lists the points it leads to: `points.1 = { position = [10, 0, 5], links = [2] }`. Its file stands in the level's own
  directory, such as `definitions/levels/zaton/patrols.ltx`, as it is read with that level alone.
- A ladder is a `placement` with a `ladder`: `ladder.size = 1, 4, 0.5`. It exists only while its level is played, so its
  file stands in the level's own directory too, such as `definitions/levels/zaton/placements.ltx`. A change to it shows
  the next time you enter the level.
- Any other object may stand in either place. In its level's own directory it exists only while that level is played, as
  a door, a lamp, a barrel, a cover or an anomaly does, and is new again at each visit. In another file it exists for
  the whole game. Items, boxes of items, creatures and smart terrains need that, and so does an object that a
  fact or a state machine must remember after the player leaves. While a volume's level is not played, `in_volume` finds
  nobody in it.
- A `sound` lists the recordings of one sound and how they play: `files`, one of which plays each time, and named
  `layers` that play together with them. Each recording is a full path, such as `sounds\weapons\shot.ogg`. A `weapon`
  names a `sound` for each of its actions in `sounds`, and an `item` the one of its use.
- A `sound_rule` gives settings to every sound in a `directory` or to the `files` it lists, and a `sound_preset` holds
  settings that several sounds or rules share. These three stand under `definitions/sounds`, which holds nothing else.
  The rules are for the sounds named by path, those of a level, a material or a script: how they play and how far
  creatures hear them. While the tree has no rule, the comments in the `.ogg` files do, and a `.wav` or a `.flac`,
  which has none, takes the defaults. `import-xray-definitions` writes the rules from those comments, and a `sound` for
  each that a weapon or an item plays. `xrf-cli sound verify` checks that the recordings are there and play, and that
  each rule is for a sound.
- A `model` names a glTF file under `models` and may draw it with other materials, so several models can share a file. A
  `rig` gives the bones of a skeleton their masses, joints and surfaces, by which a body falls and a bullet strikes it,
  and a `clip_set` tells how the clips of a file play. All three stand under `definitions/models`, which holds nothing
  else. A model plays the clips of the sets in its `clip_sets`, and of two clips with one name the first in that order.
  The clips in the model's own file come before them all, unless a set is of that file. `xrf-cli model verify` checks
  that the files, materials, rigs and clip sets they name exist.
- X-Ray's own models stay under `meshes`. A name such as `dynamics\box\plank` finds `models/dynamics/box/plank.glb`
  before `meshes/dynamics/box/plank.ogf`, but a mod's file of either kind wins over the game's.
  `xrf-game validate-configs` warns of a `visual` whose model has no file, and of an `.ogf` that a mod puts over a glTF
  model.
- A `faction` says how the people in it regard other factions, as numbers in `regards`:
  `regards = { dolg = 5000, freedom = -5000 }`. A `species` says the same for every pair that is not two people. A
  `relation_scale` for each of the two cuts the numbers into levels, such as enemy and friend. A tree with factions
  needs `[relation_scale.faction]`, and one with species `[relation_scale.species]`. A `creature` names its `species`,
  a squad's `entity` its `faction`, and a stalker has the faction of its character unless its `placement` names one.
  Nobody in the game acts on relations yet. In the console of a development run, `relations faction dolg` shows them,
  and `relations object <object>` shows how somebody and the player regard each other.
- A condition joins facts and functions by `and`, `or`, `not` and brackets, as in
  `robbed and item_count(actor, medkit) >= 2`. [Conditions](../conditions.md) explains how to write one.

## Templates

The page of each kind has a template with every field. Copy it into an `.ltx` file in `definitions`, name the
definition, fill in what is left empty, and take the `;` off the other fields you want.
[`xrf-game validate-configs`](../command-line/validate-configs.md) then lists every mistake with its file and line.

## Schemas

For tools, the game writes the same reference as
[schema files](../../cli/guides/check-configs.md#describe-a-section-with-a-schema):

```powershell
xrf-game export-schemas C:\Games\xrf\schemas
```

Each kind gets a file, such as `weapon.schema.ltx`, with the type, the limits and the description of every field.
[`xrf-cli ltx verify`](../../cli/guides/check-configs.md#check-definitions-of-the-native-game) checks definitions with
them where the game is not installed. Keep the files outside `definitions`, where the game would read them as
definitions. Export them again after an update of the game, since they match the version that wrote them.

## Kinds

<!-- @reference -->
