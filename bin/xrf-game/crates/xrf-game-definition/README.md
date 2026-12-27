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

- Names are lowercase letters, digits, `_` and `-`.
- A list of values is one line, separated by commas. A list of records is numbered from 1 with no gap.
- A numbered record may be one line in braces. This only shortens its dotted fields: `1 = { amount = 2 }` is
  `1.amount = 2`, in a patch too. A record inside it takes lines of its own: `1.steps.1 = { wait = 5 }`.
- A position, a rotation or a colour is three numbers separated by commas: `position = 0.02, -0.01, 0.15`.
- Inside braces, a list, a position or a colour stands in square brackets, and only there:
  `1 = { bones = [head, neck], armor = 0.3 }`. A comma in brackets or quotes does not end a field.
- A text may be quoted, so it can contain `;` or `//`; on one line, only the first quoted text can. A text in a list
  cannot contain a comma, quoted or not.
- A file is UTF-8, and a definition is written whole in one file. There is no `#include`, parent or deletion.

## Layers

A layer is the base game or a mod, and later ones build on earlier ones. Only a header marked `!` changes an
existing definition.

```ltx
![weapon.wpn_ak74]
fire.rate = 600
!hud_scale
>fire.modes = burst
<fire.modes = single
```

This sets a field, unsets another so its default returns, adds to a list and removes from one. Unsetting a part or a
numbered list clears all of it, and the same patch may then write it again: `!changes.1` with `changes.1 = { ... }`
replaces a whole record, which the braces alone do not. The order of files and lines inside a layer never matters.

## Kinds

```rust
use xrf_game_definition::{Definition, DefinitionKind, DefinitionLayer, DefinitionLoader, DefinitionSource};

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
let mut loader = DefinitionLoader::new(&[layer]);
let weapons = loader.read::<Weapon>();

assert!(loader.finish().is_empty());
assert_eq!(weapons["wpn_ak74"].rate, 570.0);
assert_eq!(weapons["wpn_ak74"].hud_scale, 1.0);
```

A field is an `f32`, `u8`, `u16`, `u32`, `bool`, `String`, a `Vec3`, an enum deriving `DefinitionChoice`, a
`DefinitionReference` to another definition, or a struct deriving `Definition`. A type with its own text form implements
`DefinitionValue`. `Option` makes a field optional and `Vec` makes it a list. The
[derive's README](../xrf-game-definition-derive/README.md) lists the attributes.

A reference uses the marker of its kind (`WeaponKind`), so a system can refer to another system's definitions without
their struct.

## Issues

`DefinitionLoader` never stops at the first issue. Use its results only when `finish` returns no failure.

- **A failure** means the game must not start: a file that does not parse, a missing field, a value of the wrong type or out of
  bounds, a name that is not declared, a definition declared twice, or a patch of a missing one.
  A system adds its own with `DefinitionLoader::push_failure`, such as two fields that do not go together.
- **A warning** does not stop it: an unknown field or kind, reported with the nearest name, a part's header with
  nothing under it, or a patch that removes something absent. A system adds its own with `DefinitionLoader::push_warning`.

While a file does not parse, the loader does not report missing names, since that file may declare them.

## Documentation

A kind's struct is its documentation: every field's doc comment, type, default, bounds and unit. The derive refuses a
field with no doc comment. The game describes the kinds a loader read (`DefinitionLoader::list_kinds`) and writes a page
and a commented template for each. Write the comments for the people who write definitions.

## Writing

`DefinitionWriter` writes one definition field by field, checked against the schema of its type. It leaves out a value
equal to the default, unless an optional part or a list's record would otherwise disappear. An unknown field and a value
of the wrong type or out of bounds become issues of the finished `WrittenDefinition`. The name is given last, so
definitions that differ only in name are equal.

## Checks

Run `cargo test --locked -p xrf-game-definition -p xrf-game-definition-derive`.
