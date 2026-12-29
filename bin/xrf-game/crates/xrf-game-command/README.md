# xrf-game-command

The game's command model. A command is declared once, and every caller (the console, the bridge, later scripts) reads,
runs and describes it from that declaration.

- The signature is derived from the command's arguments type.
- Values are read from a console line's words or from JSON.
- Help, usage and the JSON schema are generated from the signature.
- A command may return a typed answer beside its text lines.

The console registers declared commands in [xrf-game-console](../xrf-game-console/README.md). The derives live in
[xrf-game-command-derive](../xrf-game-command-derive/README.md).

## Use

Declare a command, read a line's words into values and arguments, and write its help and line back:

```rust
use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandValues, Development};

struct Step;

impl CommandDeclaration for Step {
  const NAME: &'static str = "step";
  const ABOUT: &'static str = "runs the game a number of ticks, then pauses it";

  type Availability = Development;
  type Arguments = StepArguments;
}

#[derive(Serialize, Deserialize, CommandArguments)]
struct StepArguments {
  /// Number of ticks to run; one by default
  #[argument(min = 1, max = 1_000)]
  ticks: Option<u32>,
}

let values: CommandValues = CommandValues::read_words(&Step::signature(), "10").expect("a count");

assert_eq!(Step::signature().format_help(), "step [ticks] - runs the game a number of ticks, then pauses it");
assert_eq!(Step::read_arguments(&values).expect("read").ticks, Some(10));
assert_eq!(values.create_line(&Step::signature()), "step 10");
```

## Declaration and signature

A command is a unit struct implementing `CommandDeclaration`:

| Item           | Meaning                                                                                                         |
| -------------- | --------------------------------------------------------------------------------------------------------------- |
| `NAME`         | The command word.                                                                                               |
| `GROUP`        | The noun when the command is a group verb (`weather set`).                                                      |
| `ABOUT`        | One-line help.                                                                                                  |
| `EXPOSURE`     | A `CommandExposure` naming a dedicated agent call, such as `pose`, which the bridge offers as `game_pose`.      |
| `Availability` | `Release` or `Development`; see below.                                                                          |
| `Arguments`    | A type deriving `CommandArguments` with serde's derives, one field per argument; `CommandNoArguments` for none. |

`signature()` returns the `CommandSignature`. Each `CommandArgument` has a name, help (the field's doc comment), a
`CommandKind` with bounds, and a `CommandPresence` (required, optional or repeated). Kinds are switch, keyword, choice,
whole, real, text, point, supplied list and rest of line.

A line gives arguments by their places. One of a single word may also be given by its name, anywhere in the line
(`start difficulty=veteran`), and one marked `is_named` only so. A command that takes the rest of its line reads by
place alone. A built line writes a name only where the place would not do.

Real and point bounds are `CommandRealBounds`. Each end is a `CommandRealEnd`: closed, open, or undeclared. An
undeclared end is limited only by the type's own range and is never mentioned in refusals, help or schema. An open bound
is refused as `factor is 0, past its bound above 0`. `is_single` marks values that narrow to `f32`.

A text word holds at most `CommandKind::LONGEST_WORD` (128) characters, and a rest-of-line argument at most
`CommandKind::LONGEST_REST` (32,768), unless the declaration says otherwise. Any channel carrying lines must accept at
least that length.

## Availability

Every declaration sets `type Availability` to `Release` or `Development`, the two markers of the sealed
`CommandAvailabilityMarker`. There is no default. The signature carries the matching
`CommandAvailability::{Release, Development}` value (`release` and `development` in the game's description), which help
and the description read.

Callers that require a level bound on the type. `create_release_line` builds a line only for a `Release` declaration, so
code that writes a player line naming a development command does not compile:

```rust,compile_fail,E0271
use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};

struct Step;

impl CommandDeclaration for Step {
  const NAME: &'static str = "step";
  const ABOUT: &'static str = "runs the game a number of ticks, then pauses it";

  type Availability = Development;
  type Arguments = StepArguments;
}

#[derive(Serialize, Deserialize, CommandArguments)]
struct StepArguments {
  /// Number of ticks to run; one by default
  ticks: Option<u32>,
}

let _ = Step::create_release_line(&StepArguments { ticks: None });
```

## Values and text

`CommandValues` is a JSON object checked against a signature.

- `read_words` reads it from a console line's words; `read_json` from JSON.
- `create_line` writes it back to words; `read_arguments` reads it into the arguments type.
- Refusals (`CommandRefusal`) use the console's wording.

The signature writes the console's `help` line and listings (`format_help`, `describe`) and the bridge's tool schema
(`create_schema`).

A unit enum becomes a choice of the names serde uses for it, taken from its own `Deserialize`, so `Difficulty` declares
its values once. Words match in any ASCII case and are stored as serde names them (`draw SQUADS`); JSON must match
exactly.

A supplied list (`#[argument(supplied = ..)]`, `CommandKind::Supplied`) is a word from a list only the host knows at run
time. The model names the list (`levels`) and the host fills it. `hold_supplied` checks read values against the list the
host gives under that name: words in any case, JSON exactly. A word matching nothing is refused with the listed values.
When the host currently has no list, the word passes unchanged. The schema stays a bounded string.

## Answers

A command that returns a typed value beside its lines implements `CommandAnswering`. Its `Answer` is a struct deriving
`CommandAnswer` and serde's `Serialize`, declared after `Arguments` in the command's file.

- Fields keep their written names and are described by their doc comments.
- Field types are `bool`, whole or real numbers, `String`, points, or an `Option` of one, written as `null` when empty.
- Every field is required, so the schema (`CommandAnswer::create_schema`) tells an agent exactly what to read.

A command without an answer returns lines only.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-command-derive -p xrf-game-command
```
