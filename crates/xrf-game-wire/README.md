# xrf-game-wire

Messages and checks the native game and its MCP bridge share to drive the game from an agent. The game reads them in
[xrf-game-endpoint](../../bin/xrf-game/crates/xrf-game-endpoint/README.md) and the bridge sends them from
[xrf-game-mcp](../../bin/xrf-game-mcp/README.md); both run the same checks, so they refuse the same input in the same
words. The crate holds five contracts:

- **Line protocol**: requests, answers and events, one JSON object a line, with every state-free bound
  (`GameRequestKind::check`).
- **Launch**: `GameLaunch`, the options a bridge starts the game with and the command line they become.
- **Attach file**: `GameAttach`, what a `--listen` game writes to `attach.json` so a bridge can find it.
- **Command model**: `CommandDeclaration` and its `CommandSignature`, what the console, the bridge and scripts call a
  command by.
- **Exposed commands**: `GameExposedCommands`, the static catalog of the commands the bridge offers as tools of their
  own, each declared here with its arguments.

## Use

Parse a request as the game does, check it, and tell its answer from an event as the bridge does:

```rust
use serde_json::json;
use xrf_game_wire::{GameLine, GameRequest, GameResponse};

let request = GameRequest::parse(r#"{"id":"7","kind":"read","what":"status"}"#).expect("a request line");

assert_eq!(request.kind.check(), None, "within every bound");

let answer: String = serde_json::to_string(&GameResponse::succeed(&request.id, json!({ "tick": 5 })))?;

assert!(matches!(GameLine::parse(&answer), Some(GameLine::Response(_))));
# Ok::<(), serde_json::Error>(())
```

## Line protocol

Each line is one JSON object. Each side skips lines it cannot read (`GameRequest::parse`, `GameLine::parse`). The
game's standard error is not piped; its log file holds every record.

- **Request** (`GameRequest`): an id and a `kind` with its arguments,
  `{"id":"3f0c9a1b-3","kind":"command","name":"camera pose","values":{"position":[1,2,3]}}`. Kinds
  (`GameRequestKind`) are `read`, `command`, `input`, `console`, `wait`, `capture` and `quit`. Ids carry a
  per-channel prefix, so a late answer to a departed bridge is never taken by the next.
- **Answer** (`GameResponse`): the id, `ok`, and a `result` or an `error` in the game's words.
- **Event** (`GameEvent`): `{"event":"ready","level":"<level>"}`, sent once the renderer reports every sector, particle
  and texture of the started game's level settled, so a capture after it shows the whole level. A game started with no
  spawn opens on its menu and sends `{"event":"ready","level":null}` once its first frame is drawn.

The game's input ending quits it, so a dead bridge never leaves a game holding its executable; an attached connection
ending is a leave, never a quit.

### Bounds

`GameRequestKind::check` holds every state-free bound. The bridge runs it before sending and the game runs it again on
receipt, so both refuse the same requests in the same words. Limits refuse rather than clamp, and numbers must be
finite, since an out-of-range `f32` would serialize as JSON `null`. Lengths count characters, not bytes.

| Bound                                      | Limit                                           |
| ------------------------------------------ | ----------------------------------------------- |
| Read rows (`GameReadSubject::MOST_ROWS`)   | 200                                             |
| Frame span                                 | above 0, at most 10 s                           |
| Object id, event tick                      | 53 bits                                         |
| `camera pose` coordinate, by its signature | 100 km                                          |
| Mouse counts, place                        | 100,000                                         |
| Wheel step                                 | 1,000 lines                                     |
| One request's input (`GameInput::LONGEST`) | 20 s, under the 30 s `GameRequest::ANSWER_WAIT` |
| Wait timeout                               | 120 s                                           |
| Wait log text, find text                   | 200 characters; find text not blank             |
| Console line, typed text                   | 32,768 characters                               |
| Key name                                   | 64 characters                                   |

### Request kinds

- **`read`** answers a developer panel as JSON by `what` (`GameReadSubject`):
  `{"id":"7","kind":"read","what":"alife","rows":50}`. Subjects are `status`, `alife` (`rows`), `events`
  (`after_tick`, `rows`, newest first), `object` (`object_id`), `find` (`text`, `rows`), `frame` (`sections` from
  `GameFrameSection`, all but `groups` and `graph` by default, and `seconds`), `weather` and `sound` (`voices`).
  Omitted counts take the panel default of 50. What a reading holds is the game's rule
  ([xrf-game](../../bin/xrf-game/README.md)).
- **`command`** runs an exposed command by its whole `name` with `values`, its arguments by name, checked against
  its signature on both sides ([Exposed commands](#exposed-commands)), and answers with the console's lines and its
  typed answer (`GameConsoleResult`: `lines`, and `value` where the command declares an answer) as
  `console` does, once the command answers: `camera pose` (`game_pose`) at the tick taking the actor's pose, at once
  while paused or for the free camera.
- **`input`** plays steps (`GameInput`, named by `type`) as window events after earlier ones, answering with the
  `delivered` count once the last step ends:
  - `press`, `down`, `up` take SDL scancode names (`W`, `Grave`, `Return`, `Left Shift`). `press` holds the key 40 ms
    (`GameInput::PRESS`, four ticks), moving the actor about 4.4 cm; walk with `down` `W`, `wait`, `up` `W` (about
    2.8 m/s).
  - `turn` steers: `dx`, `dy` mouse counts (0.0025 rad each at default sensitivity; 628 is a quarter turn right) over
    `ms` (300 by default), spread as one motion per 10 ms tick. It also turns a flying free camera.
  - `move` turns by its whole count in one event; with both `x` and `y` it also places the pointer.
  - `drag` (`x`, `y` to `to_x`, `to_y`, `button`, `ms`) presses, moves in steps at least 25 ms apart and releases.
    Hand-made `mouse_down`/`mouse_up` sequences need a wait of about 50 ms before the first move and after the last,
    since steps without waits arrive in one frame.
  - `text`, `click`, `wheel` and `wait` complete the set. `GameInput::get_length` gives each step's duration.
- **`console`** runs a line as the drawer does and answers with the console's lines, and a command's typed answer
  where it declares one (`GameConsoleResult`).
- **`wait`** (`GameWaitRequest`) waits for one `goal` (`GameWaitUntil`): `tick`, `ticks` past the latest frame,
  `game_seconds` past the latest frame, `log` (`text` in a later record's message or target), or `flow` (`menu`,
  `loading` or `playing`, `GameWaitFlow`, met once its `console` line answered):
  `{"id":"9","kind":"wait","goal":"ticks","ticks":10,"timeout_ms":5000,"console":"step 10"}`. The optional `console`
  line runs once the wait is armed, so the line that meets the goal goes in the same request. A met goal answers `met`,
  `flow`, `tick`, `timeOfDay`, `simState`, `line` and `console`. It fails at `timeout_ms` (30,000 by default) naming
  where it stood, or at once when the loop is stopped or paused short of a tick or time goal. Log waits see only records
  the logger takes, never a console line's own echo.
- **`capture`** writes the next frame as a PNG in `mode` (`GameCaptureMode`): `tools` (the presented frame, default)
  or `clean` (the world alone). It answers, once written off the main thread, with `path`, `widthPx`, `heightPx`,
  `sizeBytes` and the `metadata` in its `xrf-game` text chunk.
- **`quit`** quits the game as its close button does.

## Launch

`GameLaunch` has one field per game command-line option a bridge may pass: `root`, `spawn` (passed as `--start`),
`load`, `mode` (`fly` or `walk`, `GameLaunchMode`), `seed`, `replay`, `record`, `paused`, `fast_forward`,
`exit_at_end`, `save_every`, `preset`, `set` (a list of `path=value`), `window_input` (`on` or `off`,
`GameLaunchWindowInput`) and `draw_hidden`. Unset fields take the game's defaults, except `draw_hidden`, which passes
`--draw-hidden` to a windowed game unless false; with no `spawn`, `load` or `replay` the game opens on its menu.
`is_headless` passes `--headless`, a replay run to its end with no window, settings or endpoint. A bridge sets it
itself: no tool's arguments read it, so a start of a game the bridge drives never asks for it.

`GameLaunch::check` refuses a start before any process runs:

- a value past its bound: paths of 1,024 characters, names of 128, a seed past 2^53 - 1, more than 64 settings or one
  past 512 characters;
- what the game refuses itself: `replay` with `load`, `spawn`, `mode` or `seed`, or with `record` naming the same file
  (a different one records the replay again); `load` with `spawn` or `seed`, which the save names; `seed`, `record` or
  `paused` with no game started; `fast_forward` or `exit_at_end` with no replay; a headless run with no replay run to
  its end, or beside `paused`, `preset`, `set`, `window_input` or `draw_hidden`; a `set` not in `path=value` form. Both
  sides judge the options by one rule set, `GameLaunchOptions`, which the game's `GameArguments::check` fills from its
  command line, and the game's tests hold each option to the bridge's verdict.

A game started with `exit_at_end` exits at its replay's end with the verdict as its code: 0 passed or recorded again,
`GameLaunch::PARTED_EXIT_CODE` (2) parted from the recording, 1 when the run failed.

`GameLaunch::create_command_line` writes each option as one `--name=value` word, so the game starts with an argument
list, never through a shell; the bridge adds `--mcp` to a windowed game's.

## Attach file

A game started with `--listen` writes `GameAttach` (loopback port, per-run token, process id) as JSON to
`GameAttach::FILE_NAME` (`attach.json`) in its directory, and removes it on exit. A bridge reads it to attach.

## Command model

A command is a unit struct implementing `CommandDeclaration`: its `NAME`, a `GROUP` where it is a noun's verb
(`weather set`), its `ABOUT` text, `IS_EXPOSED` where agents call it as a tool of its own, its `AVAILABILITY` (a
`CommandAvailability`: `Shipping`, `Cheat` or `Development`, with no default, so every declaration states which builds
hold it), and its `Arguments` type, derived with `CommandArguments`
([xrf-game-wire-derive](../xrf-game-wire-derive/README.md)) beside serde's derives, so its arguments are declared once,
as fields; one taking nothing takes `CommandNoArguments`. `signature()` gives its `CommandSignature`: each
`CommandArgument`'s name, help (its field's doc), `CommandKind` with bounds (switch, keyword, choice, whole, real, text,
point, supplied list, rest of the line) and `CommandPresence` (required, optional, repeated). A real's and a point's
bounds are `CommandRealBounds`: each end a `CommandRealEnd`, taken itself, open, or undeclared and left to its type's
own range, which no refusal, help or schema names (`factor is 0, past its bound above 0`), and the `f32` it narrows to
where its type is one.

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

```rust
use serde::{Deserialize, Serialize};
use xrf_game_wire::{CommandArguments, CommandAvailability, CommandDeclaration, CommandValues};

struct Step;

impl CommandDeclaration for Step {
  const NAME: &'static str = "step";
  const ABOUT: &'static str = "runs the game a number of ticks, then pauses it";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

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

## Exposed commands

An exposed command's declaration (`IS_EXPOSED`) and its `Arguments` live here rather than in the game, so the bridge
reads its signature before any game runs and both sides check a call against it. The `Arguments` type stays first in
its command's file, as every declaration's does; the game implements the console's `run` for the wire's type in an
aspect file of its own (`bin/xrf-game/src/tools/control/game_camera_pose_command_run.rs`) and registers it.

`GameExposedCommands::ALL` lists each as a `GameExposedCommand`: its tool's name (`game_pose`), its declaration's
`signature` and, made by `answering::<C>`, its answer's schema, a `const` that refuses, as it compiles, a command not
declared exposed. The bridge lists one tool per entry after its own, its description the signature's `describe` lines,
its input schema `create_schema` and its output schema `create_answer_schema`, and calls it as
a `command` request with the tool's arguments as values; `read_values` checks them, and `GameRequestKind::check`
refuses a name not in the catalog. The game runs the values through `ConsoleRegistry::execute_values`, the same `run`
a console line reaches.

A command answering a typed value beside its lines implements `CommandAnswering`, its `Answer` a struct deriving
`CommandAnswer` (serde's `Serialize` beside it), declared after its `Arguments` in its command's file
(`GameCameraPoseAnswer`). Each field is named as written and described by its doc: a `bool`, a whole or real number, a
`String` or a point, an `Option` one written as null when empty; every field is required, so the schema says what an
agent reads. The game's `run` answers `ConsoleAnswer::answer::<C>(lines, &answer)`, the console shows the lines, and
the bridge gives the lines as text and the value as the call's structured content. A command declaring none answers
lines alone. Today the catalog lists `camera pose`; an exposed command adds its file and one entry.

## Checks

Run `cargo test --locked -p xrf-game-wire`. The bridge's tests hold each tool schema's enums and bounds against this
crate's types and constants.
