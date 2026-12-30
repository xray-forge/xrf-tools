# Check and format configs

Two commands work on [`.ltx` and `.ini` files](/start/ltx-files) alone, without the rest of the game.
[`ltx verify`](/cli/ltx/verify) finds mistakes in them, and [`ltx format`](/cli/ltx/format) gives them all the same
layout.

## Find mistakes

```powershell
xrf-cli ltx verify ./gamedata/configs
```

```txt
Ltx unreadable entry in './gamedata/configs\creatures\m_boss.ltx' : Invalid error: Failed to inherit unknown section [m_controller_normal] when reading ltx file (creatures\m_boss.ltx)
Ltx scheme error in './gamedata/configs\weapons.ltx' [wpn_example] cost : Invalid value, unsigned 32 bit number is expected, got '-5'
Check failed: 2 finding(s)
```

The command reads every config with the files it includes, and exits with code 3 if it finds a problem. Add
[`--verbose`](/cli/shared-options#verbose) to see the rule of each finding:

| Rule              | Found when                                                                                                                                               |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ltx.unreadable`  | A config has a syntax error or two sections of one name, or a section inherits from one that does not exist. Nothing else in the config is checked       |
| `ltx.include`     | A config includes a file that does not exist, which stops the game                                                                                       |
| `ltx.inheritance` | A section inherits from one that comes later, which stops the game                                                                                       |
| `ltx.scheme`      | A section does not fit [its schema](#describe-a-section-with-a-schema), or the schema has an error or does not exist                                     |
| `ltx.dialect`     | Only with [`--dltx`](/cli/guides/dltx-patches), which Anomaly needs. A patch or a parent has no effect, such as a patch of a section that does not exist |

[What happens with a mistake](/start/ltx-files#what-happens-with-a-mistake) lists what the game does with such
mistakes, and which ones the command does not find.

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
in `.scheme.ltx`. Its own name starts with `$`:

```ini
[$my_weapon]
$strict = true
cost = u32
ammo_class = string[]
weapon_class = ?enum:rifle,shotgun,pistol
fire_point = ?tuple:f32,f32,f32
```

Name it in every section that it describes:

```ini
[wpn_example]
$scheme = $my_weapon
cost = 12000
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
```

| In a schema          | The value is                                                                          |
| -------------------- | ------------------------------------------------------------------------------------- |
| `string`             | Any text, but not empty                                                               |
| `u32`, `i32`, `f32`  | A whole number from 0, any whole number, or a number. `u8`, `i8`, `u16` and `i16` too |
| `bool`               | `true` or `false`, and not `on` or `1`                                                |
| `vector`             | Three numbers                                                                         |
| `rgb`, `rgba`        | A colour, as three or four numbers                                                    |
| `section`            | The name of a section that exists                                                     |
| `section:none`       | The same, or the word `none`. Several words are separated by commas                   |
| `condlist`           | A list of conditions, as the logic of NPCs has                                        |
| `enum:a,b`           | One of the words listed                                                               |
| `const:a`            | Exactly this                                                                          |
| `tuple:string,f32`   | Several values of these kinds, in this order                                          |
| Any of them and `[]` | A list                                                                                |

- A `?` in front makes the field optional. An optional `string`, `section`, `condlist` or list can also be empty.
- A missing field that is not optional is an error.
- With `$strict = true`, a field that the schema does not name is an error too. Without it, such a field is not checked.
- The field name `*` stands for all fields that the schema does not name.
- A list of tuples needs another sign between the values of one tuple, because commas separate the tuples.
  `tuple@pipe:string,f32[]` describes `a|1, b|2`.
- An `enum` in a tuple needs parentheses around it: `tuple:f32,(enum:a,b)`.
- A type that does not exist, or a field written twice in one schema, is an error in the schema itself. The rest of the
  schema is still checked.
- A schema file with a syntax error is reported once. Until it is fixed, sections are not checked if they use its
  schemas, or those of a file that includes it.
- A section without `$scheme` is not checked against any schema.
