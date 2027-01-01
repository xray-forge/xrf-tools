# Check and format configs

Two commands work on the `.ltx` and `.ini` files of
[X-Ray configs](/start/ltx-files#differences-from-x-ray-configs) alone, without the rest of the game.
[`ltx verify`](/cli/ltx/verify) finds mistakes in them, and [`ltx format`](/cli/ltx/format) gives them all the same
layout.

## Find mistakes

```powershell
xrf-cli ltx verify ./gamedata/configs
```

```txt
Ltx unreadable entry in './gamedata/configs\creatures\m_boss.ltx' : Invalid error: Failed to inherit unknown section [m_controller_normal] when reading ltx file (creatures\m_boss.ltx)
Ltx schema error in './gamedata/configs\weapons.ltx' [wpn_example] cost : '-5' is no whole number from 0 to 4294967295
Check failed: 2 finding(s)
```

The command reads every config with the files it includes, and exits with code 3 if it finds a problem. Add
[`--verbose`](/cli/shared-options#verbose) to see the rule of each finding:

| Rule              | Found when                                                                                                                                               |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ltx.unreadable`  | A config has a syntax error or two sections of one name, or a section inherits from one that does not exist. Nothing else in the config is checked       |
| `ltx.include`     | A config includes a file that does not exist, which stops the game, or a schema file                                                                     |
| `ltx.inheritance` | A section inherits from one that comes later, which stops the game                                                                                       |
| `ltx.schema`      | A section does not fit [its schema](#describe-a-section-with-a-schema), or the schema has an error or does not exist                                     |
| `ltx.dialect`     | Only with [`--dltx`](/cli/guides/dltx-patches), which Anomaly needs. A patch or a parent has no effect, such as a patch of a section that does not exist |

The command does not find these mistakes:

- a field written twice in a section: the game uses the last one;
- a field above the first section: the game ignores it;
- a line of more than about 4000 characters: the game stops;
- a UTF-8 file with a byte order mark (BOM): the game ignores its first line.

A file that no other file includes is read by itself. If it is left over and the game never opens it, its sections may
inherit from ones that it cannot find, as in the first line above. Such a finding does not concern the game.
[List the files](/cli/guides/inspect-configs#list-the-files) to see what includes a file.

The configs of a mod often include files that only the game has. If you check the mod's directory by itself, every such
file is reported as missing.

[`xray-gamedata verify`](/cli/guides/check-gamedata) makes the same check under
[rule names of its own](/cli/guides/gamedata-rules#ltx), and also looks at what the values refer to, such as textures
and sounds.

## Format

```powershell
xrf-cli ltx format ./gamedata/configs
```

This rewrites the `.ltx` files that are not formatted. Name an `.ini` file itself to format it. To see which they are
without changing them, for example before a commit, add `--check`. It exits with code 3 if there are any:

```powershell
xrf-cli ltx format ./gamedata/configs --check
```

```txt
Not formatted: ./gamedata/configs\weapons\w_gd5.ltx
Format issues with 567/1944 files in 175 ms
Check failed: 567 finding(s)
```

If any file has a syntax error, no file is changed. The command names every such file and its error. Correct them and
format again.

Configs in archives cannot be rewritten. If you name an installed game, the command lists them, so that you know they
were not formatted.

## Describe a section with a schema

A schema says which fields a section may have and what their values are. It is a section too, in a file whose name ends
in `.schema.ltx`. Its own name starts with `$`:

```ltx
[$my_weapon]
cost = u32
ammo_class = string[]
weapon_class = { enum = [rifle, shotgun, pistol], optional = true }
hit_power = { type = f32, minimum = 0, maximum = 1 }
fire_point = ?vector
```

Name it in the section that it describes:

```ltx
[wpn_example]
$schema = $my_weapon
cost = 12000
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
hit_power = 0.5
```

- A section that inherits from `wpn_example` has the same schema, unless it names another.
- A section with an `@` in its name takes the schema of the part before it. `[wounded@guard]` takes `$wounded` without a
  `$schema` line, if there is such a schema.
- Any other section is not checked. `ltx verify` prints the share of sections that it checked.

`ltx verify` reads all schema files of the directory together, so a schema can use one from another file. Do not include
these files in a config.

### Fields

Each line of a schema describes one field. After the `=` stands the type of its value:

| Type                      | The value is                                                                                 |
| ------------------------- | -------------------------------------------------------------------------------------------- |
| `string`                  | Any text, but not empty                                                                      |
| `u32`, `i32`, `f32`       | A whole number from 0, any whole number, or a number. `u8`, `i8`, `u16` and `i16` too        |
| `bool`                    | `true` or `false`, and not `on` or `1`                                                       |
| `vector`                  | Three numbers                                                                                |
| `rgb`, `rgba`             | A colour, as three or four numbers                                                           |
| `section`                 | The name of a section in the same config, or in a file that it includes                      |
| `condlist`                | A list of conditions, as the logic of NPCs has                                               |
| `any`                     | Anything. It is not checked                                                                  |
| A type and `[]`: `u32[]`  | A list, with commas between the values. A value cannot have commas itself, as a `vector` has |
| `?` and a type: `?string` | The same, but the field can be missing                                                       |

- A missing field without the `?` is an error.
- A field that the schema does not describe is an error. Add `* = any` to allow all others, or `* = f32` to allow them
  with a type. Such a line never requires a field, so it has no `?`.
- An optional `string`, `section`, `condlist` or list can also be empty, such as `sound =`. A number cannot.

Write braces when the type alone is not enough:

| In braces                                          | The value is                                                        |
| -------------------------------------------------- | ------------------------------------------------------------------- |
| `{ enum = [on, off] }`                             | One of these words                                                  |
| `{ type = f32, minimum = 0, maximum = 1 }`         | A number in this range, with both ends                              |
| `{ type = f32, exclusive_minimum = 0 }`            | A number above 0. `exclusive_maximum` is the same for the other end |
| `{ tuple = [string, f32] }`                        | These values, in this order. The last ones can have a `?`           |
| `{ items = { enum = [ray, box] }, min_items = 1 }` | A list of such values, with at least one. There is `max_items` too  |
| `{ any_of = [section, { enum = [none] }] }`        | Any of these: here a section, or the word `none`                    |

Add `optional = true` inside the braces instead of a `?` in front. Keep the braces on one line, however long it is.

### Fields with similar names

A name in quotes is a [regular expression](https://docs.rs/regex/latest/regex/#syntax). This line describes `bone_1`,
`bone_25` and so on:

```ltx
[$my_body]
"bone_\d+" = f32
```

It does not require any of these fields, so it has no `?`.

Use quotes for a name with a dot too, and put a `\` before the dot:

```ltx
[$my_ammo_box]
"ammo_5\.45x39_fmj" = u32
```

### Share fields between schemas

A schema inherits the fields of others, as any section does:

```ltx
[$my_sniper]:$my_weapon
zoom = { type = f32, exclusive_minimum = 0 }
```

The parent can be in another file. A `*` line is not inherited.

If some fields depend on the value of another, put them in a schema of their own, and name it with `mapping` and the
value:

```ltx
[$my_shape]
kind = { enum = [ball, box] }
kind.mapping.ball = $my_ball

[$my_ball]
radius = f32
```

A section with `kind = ball` needs a `radius` too. With `kind = box`, a `radius` is an error.

### Mistakes in a schema

`ltx verify` reports them like those in configs:

```txt
Ltx schema error in './gamedata/configs\weapons.schema.ltx' [$my_weapon] cost : 'u33' is no type; did you mean 'u32'?
```

The other fields of the schema are still checked. If a schema file has a syntax error, its schemas are not there, and
sections that use them are not checked until you correct it.

## Check definitions of the native game

The native game has [definitions](/game/definitions/) in place of configs. To check them without the game, take the
schema files that it [exports](/game/definitions/#schemas):

```powershell
xrf-cli ltx verify ./gamedata/definitions --schemas ./schemas
```

```txt
./gamedata/definitions/items.ltx:12: failure: [effect.bread] clock: 'gaem' is no choice; did you mean 'game'?
```

The command reads every `.ltx` file of the directory together and applies the patches before it checks. A failure ends
it with code 3, and a warning, such as a field that nothing reads, does not. With `--verbose`, each names its rule:
`ltx.definition` for a mistake in a definition, and `ltx.schema-file` for one in a schema file.

References between definitions are checked once every file reads. The command leaves some checks to the game's own
[`validate-configs`](/game/command-line/validate-configs):

- conditions, names of entities, and rules between fields;
- whether a definition stands in the right directory: `definitions/levels/<level>/` holds the patrols and placements of
  that level alone, `definitions/sounds/` the settings of sounds, and `definitions/models/` models, rigs and clip sets;
- whether a rule of sounds has either a `directory` or `files`;
- whether anything uses a definition.
