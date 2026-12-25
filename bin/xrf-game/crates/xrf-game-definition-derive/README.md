# xrf-game-definition-derive

Provides the `Definition` and `DefinitionChoice` derives that [xrf-game-definition](../xrf-game-definition/README.md)
re-exports.

Depend on `xrf-game-definition` and use the derives from there. The expansions refer to `::xrf_game_definition` and do
not compile without it.

## `Definition`

The derive takes a struct with named fields and writes both what it holds (`DefinitionPart::describe`) and its reading.

- With `#[definition(kind = WeaponKind)]` the struct is what a kind's definitions read into. Without it, the struct is
  a part another one holds.
- A field is named as it is written. Its doc comment is its help, and a field without one is refused, as is the struct.
- The type says how the field is written: a value, a part, or a `Vec` of either. An `Option` may be left out, a `Vec`
  left out is empty, and anything else is required.

`#[field(..)]` takes:

- `default = ..`: what a value left out reads as, a literal written as the file would write it.
- `min`, `max`: the bounds of a number, or of each number of a list or a vector. `above` and `below` leave the bound itself out.
- `unit = ".."`: what the number counts, such as `"metres"`.

## `DefinitionChoice`

The derive takes an enum of plain variants. Each is one word, the variant's name in snake case (`HasDuration` is
`has_duration`), and its doc comment is the word's help.

## Checks

Run `cargo test --locked -p xrf-game-definition-derive -p xrf-game-definition`. This crate tests what the derives
refuse. `xrf-game-definition` tests what they write, because the expansions name its types.
