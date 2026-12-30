# LTX files

Most settings of an X-Ray game are in `.ltx` files: the price of a weapon, the health of a monster, the logic of an NPC.
They are plain text that any text editor opens, in the `configs` directory of [unpacked game files](/start/game-files).

```ltx
; Settings of one weapon
#include "weapons\w_base.ltx"

[wpn_example]:wpn_base
cost = 12000 ; in roubles
ammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap
```

- `[wpn_example]` starts a **section**, which describes one thing.
- `cost = 12000` is a **field** of the section, with its name and its value.
- `:wpn_base` copies the fields of another section, its **parent**.
- `#include` reads another file, here the one with the parent.
- `;` starts a comment.

On this page, "the game" is a game on the X-Ray 1.6 engine, such as Call of Pripyat. Anomaly reads some things
[in another way](/cli/guides/dltx-patches#what-dltx-changes). The rules are the same for `.ini` files.

## Sections and fields

A section lasts until the next header or the end of the file. Each field stands on a line of its own:

```ltx
[my_section]
cost = 100
title =
silent
```

- The first `=` ends the name, so a value can contain `=` too.
- A field can have no value, with or without the `=`. `title` and `silent` are both empty.
- Spaces at the start of a line and around `=` do not matter, nor do empty lines.
- A line can have about 4000 characters. A longer one stops the game.

## Comments

`;` or `//` starts a comment, which ends with the line. Prefer `;`, which [`ltx format`](/cli/ltx/format) writes for
both.

A web address or another value with `//` or `;` in it needs quotes, or the rest of it becomes a comment:

```ltx
link = "https://example.com"
```

Only the first pair of quotes on a line protects them.

## Spaces and quotes

The game removes all spaces from a value, except between quotes:

| Written                 | The game reads  |
| ----------------------- | --------------- |
| `name = old rifle`      | `oldrifle`      |
| `name = "old rifle"`    | `"old rifle"`   |
| `ammo = ammo_a, ammo_b` | `ammo_a,ammo_b` |

`xrf-cli` shows values with their spaces, as they are written.

Close a quote on the same line. The game would read the next lines into the value, and `xrf-cli` reports an error.

## Names

- **Sections**: upper and lower case are the same. `[WPN_AK74]` and `[wpn_ak74]` are one section.
- **Fields**: upper and lower case differ. `Cost` is not `cost`, and the game does not find it.
- Use letters, digits, `_`, `-` and `.`. Other characters often work, but some start a comment or a patch.
- Spaces inside the brackets belong to the name: `[ wpn_ak74 ]` is a different section.

Section names are unique among all files that include each other. If a section has the same field twice, the last one
counts.

## Inherit from other sections

Name the parents after the header, separated by commas:

```ltx
[base]
cost = 100
weight = 1

[heavy]
weight = 5

[box]:base, heavy
cost = 300
```

`box` has a cost of 300 and a weight of 5:

1. The fields of the parents are copied in their order, so a later parent wins over an earlier one.
2. The section's own fields win over all parents.

A section cannot remove a field that it inherits, only give it another value or an empty one.

The `:` comes straight after the `]`. A parent must come before the section that uses it, in the same file or in one
that is included earlier.

## Include other files

```ltx
#include "weapons\w_ak74.ltx"
```

- The path starts from the directory of the file with the `#include`, and needs quotes.
- The file is read at this place. Put includes at the top, before the first section: the sections of an included file
  cannot inherit from the section right above the `#include`.
- The game stops if the file does not exist.
- Include a file only once. Its sections would exist twice.
- `xrf-cli` accepts only `.ltx` files, and no `..` in the path.

`xrf-cli`, Anomaly and new versions of OpenXRay also accept a `*`, as in `#include "weapons\w_*.ltx"`. The original
Call of Pripyat does not, and stops.

## Lines before the first section

A field above the first header belongs to no section, and the game ignores it. In a file with sections it is usually a
comment without its `;`.

Some files have no sections at all, such as `default_controls.ltx`. They are lists of console commands, not configs.

## Values

A file does not say what kind of value a field has. That depends on what reads it, which takes the text as one of these:

| Kind         | Example            | How it is read                                                                    |
| ------------ | ------------------ | --------------------------------------------------------------------------------- |
| Number       | `0.5`              | Up to the first character that does not fit: `1,5` is 1, and a word or `"5"` is 0 |
| Yes or no    | `true`             | `true`, `on`, `yes` and `1` mean yes, in any case. Everything else means no       |
| Vector       | `0, 1.5, 0`        | Numbers separated by commas. Missing ones are 0                                   |
| List         | `ammo_a, ammo_b`   | Values separated by commas                                                        |
| Section name | `wpn_ak74`         | The section of this name, in upper or lower case                                  |
| Condlist     | `{+info} one, two` | The first entry whose conditions hold                                             |

The game does not report a wrong number or word. A [schema](/cli/guides/check-configs#describe-a-section-with-a-schema)
finds them.

Condlists are used in the logic of NPCs and places. In `{+info} one, two`, the result is `one` if the player has the
info portion `info`, and `two` if not. An entry can also have actions between `%` signs, which run when it is chosen.
The [XRF book](https://xray-forge.github.io/xrf-book/script_engine/configs_condlists.html) describes them in full, and
[Conditions](/game/conditions#condlists-in-x-ray-configs) says how the native game reads them.

## Fields that start with `$`

To the game, they are fields like any other. The sign marks information for tools and editors, such as `$spawn` in the
original configs.

`$schema` names the schema that describes the section, for `xrf-cli` and the editor:

```ltx
[wpn_example]
$schema = $my_weapon
cost = 12000
```

[Describe a section with a schema](/cli/guides/check-configs#describe-a-section-with-a-schema) shows how to write one.

## Encoding and line endings

Save the files as **Windows-1251**, which some editors call "Cyrillic (Windows)". `xrf-cli` reads Russian text saved as
UTF-8 as other letters, without an error.

A file with only English text is the same in UTF-8, if it has no byte order mark (BOM). With one, the game does not
understand the first line. If that line is a header, the section is lost.

Windows and Linux line endings both work. `ltx format` writes those of Windows.

## What happens with a mistake

| Mistake                                      | The game                            | [`ltx verify`](/cli/ltx/verify) |
| -------------------------------------------- | ----------------------------------- | ------------------------------- |
| Two sections of one name                     | Stops                               | Reports it                      |
| A parent that does not exist, or comes later | Stops                               | Reports it                      |
| A header without its `]`                     | Stops                               | Reports it                      |
| A space before the `:` of the parents        | Loads the section without parents   | Reports it                      |
| A quote that is not closed                   | Reads the next lines into the value | Reports it                      |
| No name before the `=`                       | Ignores the line                    | Reports it                      |
| A misspelled field                           | Does not find it                    | Reports it, with a schema       |
| A wrong value                                | Does not report it                  | Reports it, with a schema       |
| The same field twice in a section            | Uses the last one                   | Does not report it              |
| A field before the first section             | Ignores it                          | Does not report it              |
| A line that is too long                      | Stops                               | Does not report it              |
| A UTF-8 file with a BOM                      | Ignores the first line              | Does not report it              |

## Tools and other formats

- [Check and format configs](/cli/guides/check-configs): find mistakes, give files one layout, describe sections with a
  schema.
- [Find a value in the configs](/cli/guides/inspect-configs): see which value the game ends up with, and which file it
  comes from.
- [Configs with DLTX patches](/cli/guides/dltx-patches): change configs of Anomaly without editing them. Patches add
  signs such as `![section]` and `>field`.
- [`ltx` commands](/cli/ltx/): all of them, with their options.

The [definitions](/game/definitions/) of the XRF game are `.ltx` files with an extended syntax: they are saved as UTF-8,
and can hold lists in brackets and records in braces.
