# xrf-game-command

The game's command model: one declaration of a command that every caller (the console, the bridge, later scripts)
reads, runs and describes it by. A command's signature is derived from its arguments' type; its values are read from a
console line's words or from JSON; its help, usage and schema are written from it; and a command may give a typed
answer beside its lines. The console registers declared commands in
[xrf-game-console](../xrf-game-console/README.md); the derives are
[xrf-game-command-derive](../xrf-game-command-derive/README.md).

## Use

Declare a command, read a line's words into its values and its arguments, and write its help and its line back:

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
  /// The ticks to run, one unless given
  #[argument(min = 1, max = 1_000)]
  ticks: Option<u32>,
}

let values: CommandValues = CommandValues::read_words(&Step::signature(), "10").expect("a count");

assert_eq!(Step::signature().format_help(), "step [ticks] - runs the game a number of ticks, then pauses it");
assert_eq!(Step::read_arguments(&values).expect("read").ticks, Some(10));
assert_eq!(values.create_line(&Step::signature()), "step 10");
```

## Declaration and signature

A command is a unit struct implementing `CommandDeclaration`: its `NAME`, a `GROUP` where it is a noun's verb
(`weather set`), its `ABOUT` text, an `EXPOSURE` where agents reach it as a call of its own (a `CommandExposure`
naming the call, `pose`, which the bridge offers as its tool `game_pose`), its `Availability` and its `Arguments`
type, derived with `CommandArguments` beside serde's derives, so its arguments are declared once, as fields; one taking
nothing takes `CommandNoArguments`. `signature()` gives its `CommandSignature`: each `CommandArgument`'s name, help
(its field's doc), `CommandKind` with bounds (switch, keyword, choice, whole, real, text, point, supplied list, rest of
the line) and `CommandPresence` (required, optional, repeated). A real's and a point's bounds are `CommandRealBounds`:
each end a `CommandRealEnd`, taken itself, open, or undeclared and left to its type's own range, which no refusal,
help or schema names (`factor is 0, past its bound above 0`), and the `f32` it narrows to where its type is one.

A text word takes at most `CommandKind::LONGEST_WORD` characters and the rest of a line at most
`CommandKind::LONGEST_REST` (32,768) unless its declaration says; a channel carrying lines holds its own bound at least
that long.

## Availability

A declaration names which runs hold it by type, `type Availability = Release;` or `Development`, the two markers of
the sealed `CommandAvailabilityMarker`, with no default, so every declaration states it. The signature carries the
marker's value, `CommandAvailability::{Release, Development}` (`release` and `development` in the game's
description), which help and the description read. A caller requiring a level bounds by the type:
`create_release_line` builds a line only for a `Release` declaration, so a player's line naming a development command
is refused where it is written:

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
  /// The ticks to run, one unless given
  ticks: Option<u32>,
}

let _ = Step::create_release_line(&StepArguments { ticks: None });
```

## Values and text

`CommandValues` is a JSON object checked against a signature, read from a console line's words (`read_words`) or from
JSON (`read_json`), written back to words (`create_line`) and read into the arguments' type (`read_arguments`).
Refusals (`CommandRefusal`) are in the console's words. The signature writes `help`'s line and lists in the console's
format (`format_help`, `describe`) and the bridge's tool schema (`create_schema`). A unit enum is a choice of the names
serde reads it by, read from its own `Deserialize`, so `Difficulty` declares its values once. A choice's word is read
in any ASCII case and held as serde names it (`draw SQUADS`), as consoles read words; its JSON is exact.

A supplied list (`#[argument(supplied = ..)]`, `CommandKind::Supplied`) is a word of a list only the host knows at run
time, named in the model (`levels`) and filled by the host: `hold_supplied` holds read values to the list the host
gives by that name, in any case for words and exactly for JSON, refusing a word none matches naming the list, and
leaves the word as given where the host gives no list now. Its schema stays a bounded string.

## Answers

A command answering a typed value beside its lines implements `CommandAnswering`, its `Answer` a struct deriving
`CommandAnswer` (serde's `Serialize` beside it), declared after its `Arguments` in its command's file. Each field is
named as written and described by its doc: a `bool`, a whole or real number, a `String` or a point, an `Option` one
written as null when empty; every field is required, so its schema (`CommandAnswer::create_schema`) says what an agent reads.
A command declaring none answers lines alone.

## Checks

Run `cargo test --locked -p xrf-game-command-derive -p xrf-game-command`.
