# xrf-game-command-derive

Provides the `CommandArguments` and `CommandAnswer` derives that [xrf-game-command](../xrf-game-command/README.md)
re-exports.

Depend on `xrf-game-command` and use the derives as `xrf_game_command::CommandArguments` and
`xrf_game_command::CommandAnswer`. The expansions refer to `::xrf_game_command` and do not compile without it. An
arguments type also derives serde's `Serialize` and `Deserialize` to read and write its values. An answer type derives
`Serialize` to write itself.

## `CommandArguments`

The derive takes a struct with named fields. Each field, in order, describes one argument:

- The argument's name is the field name. A serde `rename` or `rename_all` is refused.
- Its help is the field's doc comment, joined into one line.
- An `Option` is optional, a `Vec` is repeated, and anything else is required.

With `named`, a line gives the argument only by its name (`actor=bandit`). It goes with any argument of one word but a
keyword.

The field type gives the argument kind:

- `bool` is an `on|off` switch. With `keyword`, it is a word equal to the argument's name, true when given (`free`,
  `cut`). `keyword` applies to a plain `bool` only.
- A whole number type, `f32` or `f64` is a number within the type's range. A whole number is also limited to 2^53 - 1
  either way, as JSON carries it. A real number's range is not named in refusals and schemas.
  - `min = ..` and `max = ..` set bounds. Each is any expression that casts to `i128` for a whole number, or that
    `f64::from` accepts for a real number.
  - `above = ..` and `below = ..` set an open bound in place of either. For a real number, the bound itself is refused
    (`above 0` in a refusal, `exclusiveMinimum` in a schema). For a whole number, the bound becomes the next whole
    number inside it.
  - An `f32` is read and written as an `f32`. It is narrowed before its bounds are checked and is written in its own
    shortest form.
- `[f32; 3]` or `[f64; 3]` is a point, x y z. Each coordinate is bounded like a real number.
- `String` is one word of at most `most = ..` characters, a `usize` that defaults to `CommandKind::LONGEST_WORD`.
  - With `supplied = ..`, the word must come from a list the host names at run time, such as `"levels"`.
  - With `rest`, the argument takes the rest of the line as written. It must be the last argument and cannot repeat.
- Any other type marked `choice` must be a unit enum. The argument is a choice of its variants as serde reads them, so
  the enum declares its values once (`GameLogLevel`).

Any argument also accepts these keys:

- `usage = ".."` replaces the derived usage text, such as `<x> <y> <z>`.
- `unlisted` hides the values of a switch, a choice or a supplied list from `help <command>` and completion. The
  argument keeps its position.

A key on a kind it does not fit is refused.

## `CommandAnswer`

The derive takes a struct with named fields. Each field, in order, describes one field of a command's typed answer and
its output schema:

- The field's name is the field name. A serde `rename` or `rename_all` is refused.
- Its description is the field's doc comment.
- Its type is a `bool`, a whole or real number type, a `String` or a three-element array of reals. Each may be wrapped
  in an `Option`, written as null when empty. Any other type is refused.
- Every field is required. An unsigned whole number field has a minimum of 0.

## Checks

Run `cargo test --locked -p xrf-game-command-derive -p xrf-game-command`. This crate tests the expansion's refusals.
`xrf-game-command` tests what the expansion describes, because the expansion names its types.
