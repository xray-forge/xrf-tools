# Check and format configs

Two commands work on `.ltx` and `.ini` files alone, without the rest of the game. [`ltx verify`](/cli/ltx/verify) finds
mistakes in them, and [`ltx format`](/cli/ltx/format) gives them all the same layout.

## Find mistakes

```powershell
xrf-cli ltx verify ./gamedata/configs
```

The command reads every config as the game does. It exits with code 3 if it finds a problem, such as:

- a syntax error, or an `#include` of a file that does not exist;
- a section that inherits from one that does not exist or comes later in the file, which stops the game;
- a value that does not fit [the schema](#describe-a-section-with-a-schema) of its section.

For Anomaly, add [`--dltx`](/cli/guides/dltx-patches). The check then also finds patches that change nothing, such as
one of a section that does not exist.

[`gamedata verify`](/cli/guides/check-gamedata) makes the same check and also looks at what the values refer to, such as
textures and sounds.

## Format

```powershell
xrf-cli ltx format ./gamedata/configs
```

This rewrites the files that are not formatted. To see which they are without changing them, for example before a
commit, add `--check`. It exits with code 3 if there are any:

```powershell
xrf-cli ltx format ./gamedata/configs --check
```

```txt
Not formatted: ./gamedata/configs\weapons\w_gd5.ltx
Format issues with 567/1944 files in 175 ms
Check failed: 567 finding(s)
```

Configs in archives cannot be rewritten. The command names them, so that you know they were not formatted.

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
| `string`             | Any text                                                                              |
| `u32`, `i32`, `f32`  | A whole number from 0, any whole number, or a number. `u8`, `i8`, `u16` and `i16` too |
| `bool`               | `true` or `false`                                                                     |
| `vector`             | Three numbers                                                                         |
| `rgb`, `rgba`        | A colour                                                                              |
| `section`            | The name of a section that exists                                                     |
| `condlist`           | A list of conditions, as the logic of NPCs has                                        |
| `enum:a,b`           | One of the words listed                                                               |
| `const:a`            | Exactly this                                                                          |
| `tuple:f32,f32`      | Several values of these kinds, in this order                                          |
| Any of them and `[]` | A list                                                                                |

- A `?` in front makes the field optional.
- With `$strict = true`, every field that the schema does not name is an error. The field name `*` stands for all
  others.
- A section without `$scheme` is not checked against any schema.
