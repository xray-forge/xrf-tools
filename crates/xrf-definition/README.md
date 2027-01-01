# xrf-definition

Reads definition files: LTX text whose every header names a kind and a definition, such as `[weapon.wpn_ak74]`. It
merges the changes of later layers over earlier ones and reports every issue with its file and line.

It knows no kind and does not access the disk. The caller passes layers of files as bytes, and the parts of each kind.
What a field may hold is checked in one of two ways: `DefinitionTreeChecker` compares the merged fields with a schema,
and [xrf-game-definition](../../bin/xrf-game/crates/xrf-game-definition/README.md) reads them into the game's own types.

```rust
use xrf_definition::{
  DefinitionIssues, DefinitionKey, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree,
};

let layer = |path: &str, text: &str| DefinitionLayer {
  files: vec![DefinitionSource {
    path: String::from(path),
    bytes: text.as_bytes().to_vec(),
  }],
};
let layers = [
  layer("weapons.ltx", "[weapon.wpn_ak74.fire]\nrate = 570\n"),
  layer("faster.ltx", "![weapon.wpn_ak74]\nfire.rate = 600\n"),
];
let parts = DefinitionKindParts::default().with("weapon", ["fire"]);
let mut issues = DefinitionIssues::default();
let tree = DefinitionTree::read(&layers, &parts, &mut issues);
let key = DefinitionKey {
  kind: String::from("weapon"),
  name: String::from("wpn_ak74"),
};
let rate = tree
  .get(&key)
  .and_then(|entry| entry.get_field("fire.rate"))
  .expect("a written field");

assert!(issues.is_empty());
assert_eq!(rate.value.to_string(), "600");
assert_eq!(rate.location.to_string(), "faster.ltx:2");
```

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
  so `[weapon.wpn_ak74.fire]` is still the part `fire`. A header has at most 32 names between dots, and so has the whole
  path of a field inside its definition.
- A part that is a map has a name of the author's in place of a number: `states.scanning.final = true`. Where the order
  of its parts counts, it is the order they are written in, a later layer's last.
- A list of values is one line, separated by commas: `modes = single, automatic`, or `modes = [single, automatic]`. A
  list of records is numbered from 1 with no gap.
- A position, a rotation or a colour is three numbers, written as a list of values: `position = 0.02, -0.01, 0.15`.
- A part or a numbered record may be one line in braces, which shortens its dotted fields: `1 = { amount = 2 }` is
  `1.amount = 2`. Records nest: `1 = { bones = [head, neck], steps.1 = { wait = 5 } }`.
- Inside braces a list needs its square brackets. Commas in brackets, quotes or parentheses do not split.
- Where the schema has `@call`, a record is written as a call: `do = give_item(actor, medkit), set_fact(paid)` is
  `do.1 = { action = give_item, entity = actor, item = medkit }`, then `do.2`. Values stand in the order of the schema's
  fields, or have names and stand last: `start(camp.guard, entity = subject)`. A field that may be left out before one
  that may not always has its name. A list of two values or more takes parentheses, `(1, 2, 3)`, and a name that no
  field has goes into the record's map, if it has one. Calls become records before layers merge, so a patch sets
  `do.1.item`.
- A text takes quotes when it starts with `[` or `{`, when it contains `;` or `//`, or when it contains a comma inside a
  list or braces. Only the first quoted text of a line can contain `;` or `//`.
- A comment starts at `;`, or at `//` with a space before it. Text that LTX would pass over or read otherwise than it
  looks is refused: anything else after a header's bracket, an unquoted `https://`, and a comment that ends up in the
  value.
- A file is UTF-8, and a definition is written whole in one file. There is no `#include` and no parent.

## Layers

A layer is a set of files read together, such as the base game or a mod, and later ones build on earlier ones. Only a
header marked `!` changes an existing definition, and only one marked `!!` deletes it.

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
since mods may do both. A definition that still refers to a deleted one fails when a reader checks its references,
naming the line that deletes it: patch or delete that too. A part is not deleted but unset, as `!sway`.

## Schemas

`DefinitionTreeChecker::check` compares each definition with the schema that governs its kind, from the
[xrf-ltx-schema](../xrf-ltx-schema/README.md) files or any other source. `DefinitionKindParts::from` takes the parts of
each kind, and where calls stand, from the same schemas, so they are read before the first definition.

A missing field, a value of another type or in another shape, and a number out of its bounds are failures. A field that
the schema does not declare is a warning, since nothing reads it. A condition or an entity's name is checked by the game
alone, and so are rules between fields, the directory a definition stands in, and whether anything uses it.

A part takes a header of its own only when the kind's schema declares its field by name. One that a pattern, `*` or a
`mapping` allows is written below the definition: `fire.rate = 570`.

The check also reports each reference to what no definition declares. A kind's schema lists the names that exist without
a definition as `@built_in`.

## Threads

Files are parsed, and definitions merged and checked, in parallel on the pool installed around the caller. Issues keep
one order whatever the number of threads.

## Issues

`DefinitionIssues` holds failures and warnings, and reading never stops at the first. A file that does not parse is left
out whole, and `DefinitionTree::is_complete` is false from then on: a definition that seems missing may be in it.

## Checks

Run `cargo test --locked -p xrf-definition -p xrf-ltx-schema -p xrf-game-definition`. The last crate's tests read the
merged fields into types: records, maps, lists and what a patch does to each.
