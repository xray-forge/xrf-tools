# xrf-game-definition

Loads the definitions of a game, such as weapons, items and effects. A system declares each kind once, as a Rust struct.
This crate reads the kind's LTX files into it, merges a mod's changes over the base game's, and reports every issue with
its file and line.

It defines no kinds and does not access the disk. The caller passes layers of files as bytes.

## Files

A definition is a header with its kind and its name, followed by its fields. A dot goes one level deeper, in a header or
in a field, and both spellings mean the same.

```ltx
[weapon.wpn_ak74]
hud_scale = 0.5
on_hit = bleeding

[weapon.wpn_ak74.fire]
rate = 570
modes = single, automatic

[effect.bleeding.changes]
1 = { attribute = health, amount = -0.1 }
2.attribute = power
2.amount = -0.2
```

- Names are lowercase letters, digits, `_`, `-` and dots, which make a namespace: `[state_machine.jup_b32.scanner_1]` is
  the state machine `jup_b32.scanner_1`. A header's name ends at the first segment that is one of its kind's own parts,
  so `[weapon.wpn_ak74.fire]` is still the part `fire`.
- A part that is a map has a name of the author's in place of a number: `states.scanning.final = true`. Where the order
  of its parts counts, it is the order they are written in, a later layer's last.
- A list of values is one line, separated by commas: `modes = single, automatic`, or `modes = [single, automatic]`. A
  list of records is numbered from 1 with no gap.
- A position, a rotation or a colour is three numbers, written as a list of values: `position = 0.02, -0.01, 0.15`.
- A part or a numbered record may be one line in braces, which shortens its dotted fields: `1 = { amount = 2 }` is
  `1.amount = 2`. Records nest: `1 = { bones = [head, neck], steps.1 = { wait = 5 } }`.
- Inside braces a list needs its square brackets. Commas in brackets, quotes or parentheses do not split.
- A text takes quotes when it starts with `[` or `{`, when it contains `;` or `//`, or when it contains a comma inside a
  list or braces. Only the first quoted text of a line can contain `;` or `//`.
- A comment starts at `;`, or at `//` with a space before it. Text that LTX would pass over or read otherwise than it
  looks is refused: anything else after a header's bracket, an unquoted `https://`, and a comment that ends up in the
  value.
- A file is UTF-8, and a definition is written whole in one file. There is no `#include` and no parent.

## Layers

A layer is the base game or a mod, and later ones build on earlier ones. Only a header marked `!` changes an existing
definition, and only one marked `!!` deletes it.

The game loads one layer so far, a tree's whole `definitions` directory. In it `!` changes what another file declares,
two files that set one field are refused, and `!!` finds nothing to delete. The files under `levels/<level>/` are read
apart, so a patch of what one of them declares stands among them too.

```ltx
![weapon.wpn_ak74]
fire.rate = 600
!hud_scale
>fire.modes = burst
<fire.modes = single

![effect.bleeding]
changes.2.amount = -0.3
changes.1 = { attribute = satiety, amount = -0.1 }
>changes = { attribute = health, amount = -0.1 }
```

The first patch sets a field, unsets another so its default returns, adds to a list and removes from one. In the second,
a dot writes one field of a record, braces write the record whole, and `>` with braces adds one after the last.
Unsetting a part or a numbered list clears all of it, and the same patch may then write it again.

A number is no name: two mods that each write `changes.3` mean two records, and the later one is warned of. Adding with
`>` gives each its own. A named part that a patch changes keeps its place, and one that it unsets and writes again goes
last. The order of files inside a layer never matters, and that of its lines only decides the order of the parts it
adds.

`!![weapon.wpn_ak74]` deletes the whole definition that earlier layers made, and takes no lines of its own. The same
layer, or a later one, may declare the name anew. A layer that still patches what an earlier one deleted is warned of,
since mods may do both. What still refers to a deleted definition is a failure that names the line deleting it: patch or
delete that too. A part is not deleted but unset, as `!sway`.

## Kinds

```rust
use xrf_game_definition::{
  Definition, DefinitionKind, DefinitionKinds, DefinitionLayer, DefinitionLoader, DefinitionSource,
};

struct WeaponKind;

impl DefinitionKind for WeaponKind {
  const NAME: &'static str = "weapon";
}

/// A firearm.
#[derive(Definition)]
#[definition(kind = WeaponKind)]
struct Weapon {
  /// How fast it fires.
  #[field(above = 0, unit = "rounds a minute")]
  rate: f32,
  /// Its size in the hands.
  #[field(default = 1.0)]
  hud_scale: f32,
}

let layer = DefinitionLayer {
  files: vec![DefinitionSource {
    path: String::from("weapons.ltx"),
    bytes: b"[weapon.wpn_ak74]\nrate = 570\n".to_vec(),
  }],
};
let mut loader = DefinitionLoader::new(DefinitionKinds::default().with::<Weapon>(), &[layer]);
let weapons = loader.read::<Weapon>();

assert!(loader.finish().is_empty());
assert_eq!(weapons["wpn_ak74"].rate, 570.0);
assert_eq!(weapons["wpn_ak74"].hud_scale, 1.0);
```

A field is an `f32`, `u8`, `u16`, `u32`, `bool`, `String`, a `Vec3`, an enum deriving `DefinitionChoice`, a
`DefinitionReference` to another definition, or a struct deriving `Definition`. A type with its own text form implements
`DefinitionValue`, and describes itself as an `OpenChoice` when definitions add to its words. A `Condition` or an
`ExpressionEntity` ([xrf-game-expression](../xrf-game-expression/README.md)) names facts and functions, so its kind is
read with `DefinitionLoader::read_in`, which is given what they may name. `Option` makes a field optional, `Vec` makes
it a list and a `BTreeMap<String, T>` of parts makes it a map, an `OrderedMap` one whose order counts.
`DefinitionNamedValues<T>` holds plain values under names of their own (`roles.scanner = actor`), and
`DefinitionReferenceMap<K, T>` holds them under the names of definitions of a kind (`protection.burn = 0.1`), each of
which must be declared. The [derive's README](../xrf-game-definition-derive/README.md) lists the attributes.

A part may have further fields that the word of one of its own picks (`DefinitionVariants`), as an action has its
parameters. The derive makes none: such a part implements `DefinitionPart` itself.

A part whose values change in play implements `DefinitionPart` itself too, and keeps its fields as written
(`DefinitionReader::list_fields`). With one of them set to another text, `DefinitionFields::read` reads them again under
the same schema, so a change made in play is refused for the same reasons as one in a file. `into_declared` leaves out
what no field declares, which a load only warns of.

The loader is given every kind it will read (`DefinitionKinds`), as the parts of a kind tell where a name ends.

A reference uses the marker of its kind (`WeaponKind`), so a system can refer to another system's definitions without
their struct.

## Issues

`DefinitionLoader` never stops at the first issue. Use its results only when `finish` returns no failure.

- **A failure** means the game must not start: a file that does not parse, a missing field, a value of the wrong type or
  out of bounds, a name that is not declared, a definition declared twice, or a patch of one that no layer declares. A
  number is held to its bounds as written and as stored, so `1e-60` is not above 0. What a patch takes away is reported
  at the patch. A system adds its own with `DefinitionLoader::push_failure`, such as two fields that do not go together.
- **A warning** does not stop it: an unknown field or kind, reported with the nearest name, a part's header with nothing
  under it, a patch or a deletion of something absent, or a patch that writes a record another mod added. A system adds
  its own with `DefinitionLoader::push_warning`.

While a file does not parse, the loader does not report missing names, since that file may declare them.

## Documentation

A kind's struct is its documentation: every field's doc comment, type, default, bounds and unit. The derive refuses a
field with no doc comment. The game describes the kinds it reads (`DefinitionKinds::list`) and writes a page and a
commented template for each. Write the comments for the people who write definitions.

## Writing

`DefinitionWriter` writes one definition field by field, checked against the schema of its type. It quotes a text that
would read as a list or a record. It leaves out a value equal to the default, unless an optional part or a list's record
would otherwise disappear. An unknown field and a value of the wrong type or out of bounds become issues of the finished
`WrittenDefinition`. The name is given last, so definitions that differ only in name are equal.

## Checks

Run `cargo test --locked -p xrf-game-definition -p xrf-game-definition-derive`.
