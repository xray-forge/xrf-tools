# xrf-game-definition

Loads the definitions of a game, such as weapons, items and effects. A system declares each kind once, as a Rust struct.
This crate reads the kind's LTX files into it, merges a mod's changes over the base game's, and reports every issue with
its file and line.

It defines no kinds and does not access the disk. The caller passes layers of files as bytes.

## Files

[xrf-definition](../../../../crates/xrf-definition/README.md) has the syntax of the files and the rules of their layers,
with an example of each.

The game loads one layer so far, a tree's whole `definitions` directory. In it `!` changes what another file declares,
two files that set one field are refused, and `!!` finds nothing to delete. The files under `levels/<level>/` are read
apart, so a patch of what one of them declares stands among them too. Those under `sounds/` are read apart as well, by
[xrf-sound-definition](../../../../crates/xrf-sound-definition/README.md).

## Kinds

```rust
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{Definition, DefinitionKind, DefinitionKinds, DefinitionLoader};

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

`DefinitionKinds::with_schemas` adds kinds that only an LTX schema declares, for another reader. The loader then knows
their names, and `refuse_other_kinds` refuses their definitions where they do not belong.

A field is an `f32`, `u8`, `u16`, `u32`, `bool`, `String`, a `Vec3`, an enum deriving `DefinitionChoice`, a
`DefinitionReference` to another definition, or a struct deriving `Definition`. A type with its own text form implements
`DefinitionValue`, and describes itself as an `OpenChoice` when definitions add to its words. A `Condition` or an
`ExpressionEntity` ([xrf-game-expression](../xrf-game-expression/README.md)) names facts and functions, so its kind is
read with `DefinitionLoader::read_in`, which is given what they may name. `Option` makes a field optional, `Vec` makes
it a list and a `BTreeMap<String, T>` of parts makes it a map, an `OrderedMap` one whose order counts.
`DefinitionNamedValues<T>` holds plain values under names of their own (`fields.scanner = actor`), and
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
field with no doc comment. The game describes the kinds it reads (`DefinitionKinds::list`), for the pages of the
documentation site, and writes an LTX schema of each. A type written by hand states its limits in what it describes
(`DefinitionValueType::NumberOrChoice`), so both show them. Write the comments for the people who write definitions.

## Writing

`DefinitionWriter` writes one definition field by field, checked against the schema of its type. It quotes a text that
would read as a list or a record. It leaves out a value equal to the default, unless an optional part or a list's record
would otherwise disappear. An unknown field and a value of the wrong type or out of bounds become issues of the finished
`WrittenDefinition`. The name is given last, so definitions that differ only in name are equal.

## Tables

`DefinitionTable` keeps the definitions of one kind as their system uses them, by id and by name. Ids count from 0 in the
order of the table, which is by name, or by each definition's own `order` where a game sets it. The table implements
`StateKeySpace`, so a save writes the name of a definition where the state holds its id, and lists each definition's
fingerprint for a load to tell what changed. A system declares its id as a newtype that implements `DefinitionId`.

## Checks

Run `cargo test --locked -p xrf-game-definition -p xrf-game-definition-derive`.
