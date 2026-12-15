# xrf-game-command-derive

The `CommandArguments` and `CommandAnswer` derives that [xrf-game-command](../xrf-game-command/README.md) re-exports.
Depend on `xrf-game-command` and name them `xrf_game_command::CommandArguments` and
`xrf_game_command::CommandAnswer`; the expansions refer to `::xrf_game_command` and do not compile without it. An
arguments type also derives serde's `Serialize` and `Deserialize`, which read and write its values; an answer type
`Serialize`, which writes it.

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

## `CommandAnswer`

A struct with named fields describes each field, in order, as one field of a command's typed answer and its output
schema: named as the field is written (a serde `rename` or `rename_all` is refused), its doc comment its description.
A `bool`, a whole or real number type, a `String` or a three-element array of reals, each optionally in an `Option`,
written as null when empty; any other type is refused. Every field is required, an unsigned whole one at least 0.

## Checks

Run `cargo test --locked -p xrf-game-command-derive -p xrf-game-command`. The expansion's refusals are tested here;
what it describes is tested in `xrf-game-command`, whose types it names.
