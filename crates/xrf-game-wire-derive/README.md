# xrf-game-wire-derive

The `CommandArguments` derive that [xrf-game-wire](../xrf-game-wire/README.md) re-exports. Depend on `xrf-game-wire`
and name it `xrf_game_wire::CommandArguments`; the expansion refers to `::xrf_game_wire` and does not compile without
it. The type also derives serde's `Serialize` and `Deserialize`, which read and write its values.

## `CommandArguments`

A struct with named fields describes each field, in order, as one argument: named as the field is written (a serde
`rename` or `rename_all` is refused), its doc comment its help, joined into one line. An `Option` is optional, a `Vec`
repeated, anything else required. The type gives the kind:

- `bool`: an `on|off` switch; with `keyword`, a word that is the argument's name, true when given (`free`, `cut`), on a
  plain `bool` only.
- A whole number type, `f32` or `f64`: a number within the type's range (a whole's within 2^53 - 1 either way, as
  JSON carries it; a real's left unnamed in refusals and schemas), or `min = ..` and `max = ..`, each any expression
  that casts to `i128` for a whole or that `f64::from` takes for a real. `above = ..` and `below = ..` are an open
  end in place of either: a real's refuses the end itself (`above 0` in a refusal, `exclusiveMinimum` in a schema), a
  whole's is the next whole number in. An `f32` is read and written as one, so it narrows before its bounds hold it
  and writes as its own shortest form.
- `[f32; 3]` or `[f64; 3]`: a point, x y z, each coordinate within its bounds, as a real's.
- `String`: one word of at most `most = ..` characters, a `usize` (`CommandKind::LONGEST_WORD` unless given); with
  `supplied = ..` a word of the list the host names at run time (`"levels"`); with `rest` the rest of the line as
  written, the last argument and never repeated.
- Any other type, marked `choice`: a unit enum, a choice of its variants as serde reads them, so the enum declares its
  values once (`Difficulty`).

Beside any of those, `usage = ".."` writes the argument's usage in place of the derived one (`<x> <y> <z>`), and
`unlisted` leaves a switch or a choice out of `help <command>`'s lists and completion; it still holds its position.
A key on a kind it does not fit is refused.

## Checks

Run `cargo test --locked -p xrf-game-wire-derive -p xrf-game-wire`. The expansion's refusals are tested here; what it
describes is tested in `xrf-game-wire`, whose types it names.
