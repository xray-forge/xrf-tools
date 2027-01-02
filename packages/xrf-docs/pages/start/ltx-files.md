# LTX files

XRF keeps what a game is made of in `.ltx` files: its items, weapons, creatures, effects and rules. They are plain text
that any text editor opens.

The format comes from the X-Ray engine. XRF adds lists, records and [schemas](#schemas) to it, and reports mistakes that
X-Ray passes over. This page describes the files of XRF. The configs of the original games and their mods follow other
rules, which [the last section](#differences-from-x-ray-configs) lists.

```ltx
; A drink that heals and lets its drinker carry more
[entity.energy_drink]
item = energy_drink

[item.energy_drink]
type = consumable
category = drink
weight = 0.3
cost = 250

[item.energy_drink.usage]
effects = energised

[effect.energised]
duration = 120
changes.1 = { attribute = health, amount = 0.1 }
modifiers.1 = { attribute = carry_weight, magnitude = 10 }
```

- `[item.energy_drink]` starts a **section**, which lasts until the next one.
- `weight = 0.3` is a **field**, with its name and its value.
- `[item.energy_drink.usage]` is a **part** of the item, one level deeper.
- `{ attribute = health, amount = 0.1 }` is a **record**: several fields on one line.
- `;` starts a comment.

## Sections

A section describes one thing, a **definition**. Its header is the kind of the thing, a dot and its name:
`[weapon.my_rifle]`, `[effect.energised]`. [Definitions](/game/definitions/) lists the kinds and the fields of each.

- Names have lowercase letters, digits, `_` and `-`. A name can have dots too, which group names that belong together:
  `[fact.jup_b32.found]`.
- A definition stands in one file, once. A second one of the same kind and name is an error.
- Two kinds can use one name, as `entity.energy_drink` and `item.energy_drink` do.
- The game reads all files under `definitions` together, so their order does not matter. There is no `#include`.
- A section does not inherit from another. To share values, name one definition in several others, as two items can name
  the same effect.

The page of each kind says which fields are required, and what the game uses for any other that you leave out.

## Parts and dots

A dot goes one level deeper, in a header or in a field. These three say the same:

```ltx
[weapon.my_rifle.gun.fire]
rate = 570
modes = single, automatic
```

```ltx
[weapon.my_rifle.gun]
fire.rate = 570
fire.modes = single, automatic
```

```ltx
[weapon.my_rifle.gun]
fire = { rate = 570, modes = [single, automatic] }
```

Use the one that reads best: a header for a part with many fields, a dot for one or two. A field written in two of these
ways at once is an error.

Some parts have names that you choose, such as the states of a [`state_machine`](/game/definitions/state_machine):

```ltx
[state_machine.my_door]
initial = closed
states.closed.transitions.opened = { to = open, if = fact.robbed }
states.open.final = true
```

## Data types

The page of each kind says what a field takes:

| Type                       | Example             | Rules                                                                    |
| -------------------------- | ------------------- | ------------------------------------------------------------------------ |
| Number                     | `0.5`, `-2`, `1e3`  | A dot before the fraction, and no unit: `0.3kg` is an error              |
| Whole number               | `30`                | Without a dot: `30.0` is an error                                        |
| Yes or no                  | `true`              | `true` or `false`, and not `True`, `on` or `1`                           |
| Word                       | `consumable`        | One of the words that the page lists, in lowercase                       |
| Text                       | `Old rifle, worn`   | Spaces and commas stay as they are                                       |
| Name                       | `energised`         | The name of another definition, without its kind                         |
| Position, rotation, colour | `0, 1.5, 0`         | Three numbers                                                            |
| [List](#lists)             | `single, automatic` | Values separated by commas                                               |
| [Record](#records)         | `{ rate = 570 }`    | Fields in braces, separated by commas                                    |
| [Call](#calls)             | `set_fact(robbed)`  | The name of an action with its values in parentheses                     |
| Condition                  | `fact.robbed`       | True or false at a given moment. [Conditions](/game/conditions) explains |

Many numbers have limits, such as a chance from 0 to 1. A value outside them is an error.

A value stands on one line, however long it is.

### Lists

A list is separated by commas, with or without square brackets around it:

```ltx
modes = single, automatic
modes = [single, automatic]
```

Inside a record the brackets are required, since a comma ends the field there. The same goes for a position or a colour:

```ltx
fire = { rate = 570, modes = [single, automatic] }
light = { color = [1, 0.5, 0.1], range = 6 }
```

### Records

A list of records is numbered from 1, without a gap. Each record is a line in braces, or fields with dots:

```ltx
[effect.hangover]
duration = 60
modifiers.1 = { attribute = power_restore, operation = multiply, magnitude = 0.5 }
modifiers.2.attribute = carry_weight
modifiers.2.magnitude = -10
```

A record can hold lists and other records.

### Calls

An [action](/game/scripting/functions) is written as a call, as a function in a [condition](/game/conditions) is. Calls are
separated by commas and run in order:

```ltx
[rule.robbery_repaid]
if = fact.robbed
do = give_item(actor, medkit), set_fact(robbed, false)
```

- The object that an action needs comes first, then its other values in the order its page lists them.
- A value can have its name instead: `give_item(actor, item = medkit)`. Values with names stand last.
- An object that an action can do without always has its name:
  `start_state_machine(camp.guard, object = event.subject)`.
- A value can be read from the game, as `event.subject` is.
  [Names and values](/game/scripting/#names-and-values) explains how.
- A position takes parentheses of its own: `spawn(dog_weak, (10, 0, -4))`.

Each call is a record of a list, numbered from 1. So a mod can change one value of the first as `do.1.item = bandage`, or
the whole call as `do.1 = give_item(actor, bandage)`. It adds one to the end with `>do = set_fact(paid)`.

### Quotes

A text needs quotes if it

- starts with `[` or `{`;
- contains `;` or `//`, which start a comment otherwise;
- contains a comma and stands in a list or a record.

```ltx
names = [Wolf, "Bes, the guard"]
link = "https://example.com"
```

Only the first pair of quotes on a line can contain `;` or `//`. The quotes surround the whole text, are not part of it,
and cannot stand inside it.

## Comments

`;` starts a comment, which ends with the line. `//` does too, after a space.

## Change a definition of another file

A header that starts with `!` changes a definition instead of adding one. A mod can change a weapon this way without
editing the file that has it:

```ltx
![weapon.my_rifle]
gun.magazine_size = 45
!gun.reload
>gun.fire.modes = 3
<gun.fire.modes = single
```

| Line                       | Effect                                                               |
| -------------------------- | -------------------------------------------------------------------- |
| `gun.magazine_size = 45`   | Sets the field. The fields that you do not write stay as they are    |
| `!gun.reload`              | Removes a field or a part, so that the field has its default again   |
| `>gun.fire.modes = 3`      | Adds to a list. A record in braces goes to the end of a numbered one |
| `<gun.fire.modes = single` | Takes a value out of a list                                          |

[Change a definition](/game/game-data#change-a-definition) says where to put the file.

## Schemas

A schema says which fields a section can have, and what each of them takes. It is LTX too, in a file whose name ends in
`.schema.ltx`. This one, for effects, is shortened. The game [writes the full ones for you](/game/definitions/#schemas):

```ltx
[$effect]
@kind = effect
clock = { enum = [simulation, game], default = simulation }
clock.description = "Clock the duration runs on."
modifiers = ?$effect.modifiers[]

[$effect.modifiers]
attribute = string
operation = { enum = [add, multiply], default = add }
magnitude = f32
magnitude.description = "Number to add, or the factor."
```

| In the schema           | Meaning                                                           |
| ----------------------- | ----------------------------------------------------------------- |
| `[$effect]`             | A schema. Its name starts with `$`                                |
| `@kind = effect`        | It describes the definitions of this kind                         |
| `f32`, `string`         | The type of a value: here a number and a text                     |
| `?` before a type       | The field can be left out                                         |
| `[]` after a type       | A list: `string[]` is a list of texts                             |
| `$effect.modifiers`     | A part, with a schema of its own                                  |
| `{ enum = [...] }`      | One of these words                                                |
| `default = add`         | The value of a field that is left out                             |
| `magnitude.description` | An explanation for people, which the editor and the site can show |

[Describe a section with a schema](/cli/guides/check-configs#describe-a-section-with-a-schema) has all the types and
limits, for schemas of your own.

## Find mistakes

[`xrf-game validate-configs`](/game/command-line/validate-configs) checks all definitions of the game. Without the game,
[`xrf-cli ltx verify`](/cli/guides/check-configs#check-definitions-of-the-native-game) checks them with the schemas:

```txt
items.ltx:5: failure: [item.energy_drink] cost: is missing
items.ltx:7: failure: [item.energy_drink] category: 'drinks' is no choice; did you mean 'drink'?
items.ltx:8: failure: [item.energy_drink] weight: '0.3kg' is no number
items.ltx:9: warning: [item.energy_drink] csot: nothing reads it; did you mean 'cost'?
```

A game does not start while there is a failure. A warning is a line that has no effect.

Save the files as UTF-8. Any other encoding is an error, if the file has letters that are not English.

## Differences from X-Ray configs

|                      | XRF definitions                        | X-Ray configs                                                                    |
| -------------------- | -------------------------------------- | -------------------------------------------------------------------------------- |
| Header               | `[weapon.my_rifle]`, a kind and a name | `[wpn_my_rifle]`, any name                                                       |
| Share fields         | Name the same definition               | Inherit: `[wpn_my_rifle]:wpn_base`                                               |
| Several files        | All under `definitions` are read       | `#include` names each file                                                       |
| Lists and records    | `[a, b]`, `{ a = 1 }`, `a.1`, `a.b`    | Only commas. A dot is a letter as any other                                      |
| Spaces in a value    | Stay                                   | Removed, except between quotes                                                   |
| The same field twice | An error                               | The last one counts                                                              |
| A wrong value        | An error, with its file and line       | Read as something else, such as 0                                                |
| Schema               | Found by the kind in the header        | Named by [`$schema`](/cli/guides/check-configs#describe-a-section-with-a-schema) |
| Encoding             | UTF-8                                  | Windows-1251                                                                     |

The [settings file](/game/files#settings-file) of the game is an `.ltx` file too. Its headers are the paths of settings,
such as `[render.frame_rate]`.
