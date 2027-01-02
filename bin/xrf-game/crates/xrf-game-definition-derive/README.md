# xrf-game-definition-derive

Provides the `Definition` and `DefinitionChoice` derives that [xrf-game-definition](../xrf-game-definition/README.md)
re-exports.

Depend on `xrf-game-definition` and use the derives from there. The expansions refer to `::xrf_game_definition` and do
not compile without it.

## `Definition`

The derive takes a struct with named fields and implements its schema (`DefinitionPart::describe`) and its reading.

- With `#[definition(kind = WeaponKind)]` a kind's definitions read into the struct. Without it, the struct is a part of
  another one.
- With `#[definition(event = on)]` the field `on` names an event, whose fields the conditions and calls of the other
  fields may name. It stands beside `kind` or alone.
- A field has the same name in the file. Its doc comment is its help, and the derive refuses a field or a struct without
  one.
- The type sets how the field is written: a value, a part, or a `Vec` of either. An `Option` is optional, a missing
  `Vec` is empty, and anything else is required unless it has a default.

`#[field(..)]` takes:

- `default = ..`: the value of a missing field, a literal as the file would write it.
- `min`, `max`: the bounds of a number, or of each number of a list or a vector. `above` and `below` exclude the bound
  itself.
- `unit = ".."`: the unit of the number, such as `"metres"`.

## `DefinitionChoice`

The derive takes an enum of plain variants. Each is one word, the variant's name in snake case (`HasDuration` is
`has_duration`), and its doc comment is the word's help. `DefinitionChoice::get_name` returns the word of
a value.

## Checks

Run `cargo test --locked -p xrf-game-definition-derive -p xrf-game-definition`. This crate tests the errors of the
derives. `xrf-game-definition` tests their expansions, which use its types.
