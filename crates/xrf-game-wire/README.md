# xrf-game-wire

Messages and checks the native game and its MCP bridge share to drive the game from an agent. The game reads them in
[xrf-game-endpoint](../../bin/xrf-game/crates/xrf-game-endpoint/README.md) and the bridge sends them from
[xrf-game-mcp](../../bin/xrf-game-mcp/README.md); both run the same line checks, so they refuse the same input in the
same words. The crate holds four contracts and names no command and no type of the game's:

- **Line protocol**: requests, answers and events, one JSON object a line, with every state-free bound
  (`GameRequestKind::check`).
- **Launch**: `GameLaunch`, the options a bridge starts the game with and the command line they become.
- **Attach file**: `GameAttach`, what a `--listen` game writes to `attach.json` so a bridge can find it.
- **Description**: `GameDescription`, the format of the game's account of its own interfaces, which the bridge lists
  its reads' tool and each exposed command's from ([Description](#description)).

## Use

Parse a request as the game does, check it, and tell its answer from an event as the bridge does:

```rust
use serde_json::json;
use xrf_game_wire::{GameLine, GameRequest, GameResponse};

let request = GameRequest::parse(r#"{"id":"7","kind":"read","name":"status","values":{}}"#).expect("a request line");

assert_eq!(request.kind.check(), None, "within every bound");

let answer: String = serde_json::to_string(&GameResponse::succeed(&request.id, json!({ "tick": 5 })))?;

assert!(matches!(GameLine::parse(&answer), Some(GameLine::Response(_))));
# Ok::<(), serde_json::Error>(())
```

## Line protocol

Each line is one JSON object. Each side skips lines it cannot read (`GameRequest::parse`, `GameLine::parse`), except
that the game answers a line with a string `id` but no request it reads (`GameRequest::read`), so a bridge and a game
built apart hear so at once. The
game's log file holds every record; its standard error says only why a command line was refused or a run failed.

- **Request** (`GameRequest`): an id and a `kind` with its arguments,
  `{"id":"3f0c9a1b-3","kind":"command","name":"camera pose","values":{"position":[1,2,3]}}`. Kinds
  (`GameRequestKind`) are `read`, `command`, `describe`, `input`, `console`, `wait`, `capture` and `quit`. Ids carry a
  per-channel prefix, so a late answer to a departed bridge is never taken by the next.
- **Answer** (`GameResponse`): the id, `ok`, and a `result` or an `error` in the game's words. A `code`
  (`GameErrorCode`) marks a refusal the bridge tells apart: `unreadable_request` for a line with an id that is no
  request, as `a 'pose' request is not one this game takes: unknown variant ...`.
- **Event** (`GameEvent`):
  `{"event":"ready","level":"<level>","description_digest":"<16 hex digits>","development":true}`, sent once the
  game started at launch is played and the renderer reports every sector, particle and texture of its level settled, so a
  request after it acts on a game in play and a capture shows the whole level. A game started with no spawn opens on its
  menu and sends `{"event":"ready","level":null,...}` once its first frame is drawn. `description_digest` is its
  description's (`GameDescriptionDigest`), `development` whether the run is a development one; both are always written.

The game's input ending quits it, so a dead bridge never leaves a game holding its executable; an attached connection
ending is a leave, never a quit.

### Bounds

`GameRequestKind::check` holds every state-free bound. The bridge runs it before sending and the game runs it again on
receipt, so both refuse the same requests in the same words. A `read`'s or `command`'s name and values are the game's
to judge: the check holds only their shape (a name not blank, an object of values, each within a console line's
bound). Limits refuse rather than clamp, and numbers must be finite, since an out-of-range `f32` would serialize as
JSON `null`. Lengths count characters, not bytes.

| Bound                                      | Limit                                           |
| ------------------------------------------ | ----------------------------------------------- |
| Mouse counts, place                        | 100,000                                         |
| Wheel step                                 | 1,000 lines                                     |
| One request's input (`GameInput::LONGEST`) | 20 s, under the 30 s `GameRequest::ANSWER_WAIT` |
| Wait timeout                               | 120 s                                           |
| Wait log text                              | 200 characters                                  |
| Console line, typed text                   | 32,768 characters                               |
| Key name                                   | 64 characters                                   |

A console line's bound is never below the command model's longest rest of a line (`CommandKind::LONGEST_REST`), so a
line the console takes whole crosses the wire; the game's tests, which link both, hold the two
(`bin/xrf-game/crates/xrf-game-tools/src/tests/game_control_layer.rs`).

### Request kinds

- **`read`** answers a read the game describes, by its `name` with `values`, its arguments by name, as JSON:
  `{"id":"7","kind":"read","name":"alife","values":{"rows":50}}`. The wire names no read: the game's description lists
  them with what each takes (`GameDescription::reads`), and the game refuses any other name, and values the read's
  signature refuses, in the console's words. What a reading holds is the game's rule
  ([xrf-game](../../bin/xrf-game/README.md)).
- **`command`** runs a command the game's description exposes (its `exposure`) by its whole `name` with `values`, its
  arguments by name, which the game reads against the command's signature, refusing in the console's words
  ([Exposed commands](#exposed-commands)), and answers with the console's lines and its typed answer
  (`GameConsoleResult`: `lines`, and `value` where the command declares an answer) as `console` does, once the command
  answers: `camera pose` (`game_pose`) at the tick taking the actor's pose, at once while paused or for the free camera.
- **`describe`** answers `GameDescribeResult`: `description`, the game's `GameDescription` whole as
  `xrf-game help --json` prints it, made once at the run's start, and `development`, the run's level:
  `{"id":"4","kind":"describe"}`.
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
  `game_seconds` past the latest frame, `log` (`text` in a later record's message or target), `flow` (`menu`, `loading`
  or `playing`, `GameWaitFlow`), or a `level`, named in any case, at `level_loaded` (kept loaded or shown, and settled)
  or `level_active` (shown and settled), a later state meeting an earlier goal; flow and level goals are met once their
  `console` line answered: `{"id":"9","kind":"wait","goal":"ticks","ticks":10,"timeout_ms":5000,"console":"step 10"}`.
  The optional `console` line runs once the wait is armed, so the line that meets the goal goes in the same request. A
  met goal answers `met`, `flow`, `tick`, `timeOfDay`, `simState`, `line` and `console`. It fails at `timeout_ms`
  (30,000 by default) naming where it stood, or at once when the loop is stopped or paused short of a tick or time goal.
  Log waits see only records the logger takes, never a console line's own echo.
- **`capture`** writes the next frame as a PNG in `mode` (`GameCaptureMode`): `tools` (the presented frame, default)
  or `clean` (the world alone). It answers, once written off the main thread, with `path`, `widthPx`, `heightPx`,
  `sizeBytes` and the `metadata` in its `xrf-game` text chunk.
- **`quit`** quits the game as its close button does.

## Launch

`GameLaunch` has one field per game command-line value a bridge may pass: `root`, `spawn`, `load`, `mode` (`fly` or
`walk`, `GameLaunchMode`), `seed`, `difficulty` (a name the game lists), `replay`, `record`, `paused`,
`fast_forward`, `exit_at_end`, `save_every`, `no_cache`, `preset`, `set` (a list of `path=value`), `window_input` (`on` or `off`,
`GameLaunchWindowInput`), `draw_hidden`, `offscreen` and `development`. Unset fields take the game's defaults, except
`draw_hidden`, which passes `--draw-hidden` to a windowed game unless false. `offscreen` passes `--offscreen`. No development option (`mode`,
`paused`) is written unasked. `development` true writes `--development`, false `--no-development`, on a windowed line
alone; unset, the game runs at its build's level. The fields name the game's verb: `replay <file>` for a `replay`, else
`load <file>` for a `load`, else `start <spawn> [seed] [difficulty]` for a `spawn`, and with none of them the bare
command line, which opens the menu.
`is_headless` names `verify <file>`, a replay run fast-forwarded to its end with no window, settings or endpoint. A
bridge sets it itself: no tool's arguments read it, so a start of a game the bridge drives never asks for it.

`GameLaunch::check` refuses a value past its bound before any process runs: paths of 1,024 characters, names of 128, a
seed past 2^53 - 1, more than 64 settings or one past 512 characters, or a `set` not in `path=value` form. Which options
go together is the game's alone to judge: it reads its command line into its launch plan and refuses a contradiction
(`replay` with `spawn`, `verify` beside `preset`) by exiting with `GameLaunch::USAGE_EXIT_CODE` (64) before
anything of a run starts, its reason on standard error, which a bridge reads until `ready`. The bridge's tests hold
every verb, option and enumerated value `GameLaunch` writes to the `launch` section of the game's pinned description.

A game started with `exit_at_end` exits at its replay's end with the verdict as its code: 0 passed or recorded again,
`GameLaunch::PARTED_EXIT_CODE` (2) parted from the recording, 1 when the run failed. No other exit means 2.

`GameLaunch::create_command_line` writes the verb, then each option as one `--name=value` word, the level and `--mcp`
on a windowed game's, then `--` and the verb's own values, so the game starts with an argument list, never through a
shell, and a value starting with a dash stays a value. A field the verb takes no value for is written as the option of
its own name (`--seed=7` beside `load`, `--spawn=all` beside `replay`), which the game refuses.

## Attach file

A game started with `--listen` writes `GameAttach` (loopback port, per-run token, process id, and its description's
digest and the run's `development` as `ready` carries them) as JSON to `GameAttach::FILE_NAME` (`attach.json`) in its
directory, and removes it on exit. A bridge reads it to attach.

## Exposed commands

The wire declares no command. A command's declaration in the game names its exposure (`CommandDeclaration::EXPOSURE`,
the call `pose` for `camera pose`), and the game's description carries it as the command's `exposure`; the bridge
lists one tool per described command with one, named `game_<call>` (`game_pose`), from the description alone. A call
is a `command` request with the tool's arguments as values: the bridge checks only that they are an object whose names
the tool's schema lists, and the game refuses a name its description exposes no call by and values the signature
refuses (`CommandValues::read_json`), then runs them through `ConsoleRegistry::execute_values`, the same `run` a console
line reaches. It answers with the console's lines and, for a command declaring a typed answer
(`CommandAnswering`), that answer as `GameConsoleResult::value`, which the bridge gives as the call's structured
content.

## Description

`GameDescription` is the game's machine-readable account of its interfaces, printed by `xrf-game help --json`, so
documentation, script annotations and an agent's tools are generated from one value. It is plain data naming no game
type, with a `format_version` (`GameDescription::FORMAT_VERSION`) and a section each:

- `launch` (`GameLaunchDescription`): the bare command line's `options` (the menu's run), `--help` and `--version`
  among them, and its `verbs` (`GameLaunchVerbDescription`), `help` among them, each with its `name`, `about`,
  positional `arguments` in the order written and `options`, each in the order its help lists them. An option or
  argument has its `name` (an option's long name, an argument's own), `help`, `value_name`, `possible_values`,
  `default`, whether it is a `flag`, whether it is `required` and its `availability` (`GameAvailability`: `release`, or
  `development` for an option only a development run takes, `--paused`).
- `console` (`GameConsoleDescription`): every command a console line runs, `help` among them, by whole name, each with
  its `about`, `availability` (`GameAvailability`: `release` or `development`), `usage`, its arguments
  as JSON Schema (`input`), its `exposure` (the exposed call, `pose`, or null) and the JSON Schema of its typed
  `answer` (or null).
- `reads` (`GameReadDescription`): every read of the running game in the game's order, each with its `name`, its
  `about` and its arguments as JSON Schema (`input`). Every run answers them. Reads naming an argument alike give it
  one kind and bounds, so a bridge can write them as one tool.

The game builds it from what it holds, so a description has a stable order and no path, time or machine fact.
`GameDescriptionDigest::of` hashes its canonical JSON (compact, keys in order) with 64-bit FNV-1a, written as sixteen
hexadecimal digits, as `ready` and the attach file carry it; a test pins one digest. The description is the build's
whole catalog in every run, so its digest is one per build; a run's level rides beside it, never in it. A bridge lists
its tools from `help --json` at its start and asks a driven game to `describe` itself where the digest it tells
differs. A later
section, such as the script API, is a field beside these.

## Checks

Run `cargo test --locked -p xrf-game-wire`. The bridge's tests hold the enums and bounds in its own tools'
schemas against this crate's types and constants.
