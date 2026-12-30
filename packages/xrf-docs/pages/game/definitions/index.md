# Definitions

What the game is made of is written in `.ltx` files, anywhere under a tree's `definitions` directory. These pages list
every kind of definition the game reads and every field of each.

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

- A header is the kind, then the definition's own name: lowercase letters, digits, `_` and `-`. Dots group names, as in
  `[fact.jup_b32.found]`.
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
  point, and `patrol walk` in the console sends a creature along it. Its points are numbered from 1, and each lists the
  points it leads to: `points.1 = { position = [10, 0, 5], links = [2] }`. Its file stands in the level's own directory,
  such as `definitions/levels/zaton/patrols.ltx`, as it is read with that level alone.
- A ladder is a `placement` with a `ladder`: `ladder.size = 1, 4, 0.5`. It exists only while its level is played, so its
  file stands in the level's own directory too, such as `definitions/levels/zaton/placements.ltx`. A change to it shows
  the next time you enter the level.
- Any other object may stand in either place. In its level's own directory it exists only while that level is played, as
  a door, a lamp, a barrel, a cover or an anomaly does, and is new again at each visit. In another file it exists for
  the whole game. Items, boxes of items, creatures and smart terrains need that, and so does an object that a
  fact or a state machine must remember after the player leaves. While a volume's level is not played, `in_volume` finds
  nobody in it.
- A dot goes one level deeper, in a header or in a field. `protection.burn` under `[armor.my_vest]` means the same.
- A list of values stands on one line, split by commas, with or without square brackets around it. A list of records is
  numbered from 1 with no gap.
- A record may stand on one line in braces, where a list, a position or a colour needs square brackets. The two lines
  `bullets.plates.1.bones = bip01_spine, bip01_spine1` and `bullets.plates.1.armor = 0.3` mean the same.
- A condition joins facts and functions by `and`, `or`, `not` and brackets, as in
  `robbed and item_count(actor, medkit) >= 2`. [Conditions](../conditions.md) explains how to write one.
- `;` and `//` start a comment. A text holding either stands in quotes, and so does one starting with `[` or `{`.
- A header starting with `!` changes a definition that another file declares: `![armor.my_vest]`. Without the mark, a
  second definition of one name is refused. Under it a line sets a field, `!weight` unsets one, and `>` and `<` add to a
  list and take from it: `>bullets.plates = { bones = [bip01_head], armor = 0.1 }`.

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
