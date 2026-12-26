# xrf-game-definition

Loads the definitions a game is made of: weapons, items, effects. A system declares each kind once, as a Rust struct,
and this crate reads the kind's LTX files into it, merges a mod's changes over the base game's, and lists everything
wrong with a file and a line.

It holds no kind of its own and never touches a disk. The caller gives it layers of files as bytes.

## Files

A definition is a header naming its kind and its name, with its fields under it. A dot goes one level deeper, in a
header or in a field, and both spellings mean the same.

```ltx
[weapon.wpn_ak74]
hud_scale = 0.5
on_hit = bleeding

[weapon.wpn_ak74.fire]
rate = 570
modes = single, automatic

[effect.bleeding.changes]
1.attribute = health
1.amount = -0.1
2.attribute = power
2.amount = -0.2
```

- Names are lowercase letters, digits, `_` and `-`.
- A list of values stands on one line, split by commas. A list of records is numbered from 1 with no gap.
- A position, a turn or a colour is three numbers split by commas: `position = 0.02, -0.01, 0.15`.
- A text may stand in quotes, which lets it hold `;` or `//`. A text in a list holds no comma, quoted or not.
- A file is UTF-8, and one file writes a whole definition. There is no `#include`, parent or deletion.

## Layers

A layer is the base game or a mod, and later ones build on earlier ones. Only a header marked `!` changes what is
declared already.

```ltx
![weapon.wpn_ak74]
fire.rate = 600
!hud_scale
>fire.modes = burst
<fire.modes = single
```

This sets a field, unsets another so its default returns, adds to a list and removes from one. Unsetting a part or a
numbered list clears all of it, and the same patch may then write it anew. The order of files and lines inside a layer
never matters.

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
`DefinitionReference` to another definition, or a struct deriving `Definition`. A type of another text implements
`DefinitionValue`. `Option` lets a field be left out and `Vec` makes it a list. The
[derive's README](../xrf-game-definition-derive/README.md) lists the attributes.

A reference names the marker of its kind (`WeaponKind`), so a system refers to another's definitions without its struct.

## Issues

`DefinitionLoader` never stops at the first issue. Use what it read only where `finish` returns no failure.

- **A failure refuses the game**: a file that does not parse, a missing field, a value of the wrong type or out of
  bounds, a name nothing declares, a definition declared twice, or a patch of nothing.
  A system adds its own with `DefinitionLoader::push_failure`, such as two fields that do not go together.
- **A warning passes**: a field or a kind nothing reads, told with the nearest name, a part's header with nothing under
  it, or a patch undoing what is not there. A system adds its own with `DefinitionLoader::push_warning`.

While a file does not parse, the loader does not report missing names, since that file may hold them.

## Documentation

A kind's struct is its documentation: every field's doc comment, type, default, bounds and unit. The derive refuses a
field with no doc comment. `DefinitionDocumentation::write` turns the kinds a loader read
(`DefinitionLoader::list_kinds`) into an index, a Markdown page for each and a commented template for each. Write the
comments for the people who write definitions.

## Writing

`DefinitionWriter` writes one definition by the schema of the type it reads into, a field at a time. A value at its
default is left out, unless it is all that says an optional part or a list's record is there. A field nothing reads, and
a value of another type or out of its bounds, are issues of the `WrittenDefinition` it finishes as, which is given its
name last, so definitions alike in all but the name are equal.

## Editing

`DefinitionSourceEditor` changes a definition in the file that declares it, given the kinds the game reads. `set` writes
one field and `unset` takes out a field, a part, a list or its last record. Every other line stays as it was written, its
comments and alignment too, and a change refused leaves the file untouched.

- A field is changed where it stands, whichever way its path is parted between the header and the line. A new one goes
  under the nearest header, or under a header of its own beside the definition.
- It refuses an unknown field, a value the field does not take, taking out a field with no default, and a gap in a
  list's numbers. What takes other fields or files to tell, such as a missing reference, is for a load to find.
- Taking out the one field that says an optional part is there writes its default, so the part stays. The part goes by
  its own path, and its empty header with it.
- It does not change patches.

## Checks

Run `cargo test --locked -p xrf-game-definition -p xrf-game-definition-derive`.
