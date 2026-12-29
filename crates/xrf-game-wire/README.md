# xrf-game-wire

Messages and checks shared by the native game and its MCP bridge. The game reads them in
[xrf-game-endpoint](../../bin/xrf-game/crates/xrf-game-endpoint/README.md) and the bridge sends them from
[xrf-game-mcp](../../bin/xrf-game-mcp/README.md). Both sides run the same checks, so they refuse the same input with the
same message.

The crate defines four contracts and names no game command or game type:

| Contract      | Type              | Content                                                                               |
| ------------- | ----------------- | ------------------------------------------------------------------------------------- |
| Line protocol | `GameRequest`     | Requests, answers and events, one JSON object per line, with every stateless bound.   |
| Launch        | `GameLaunch`      | The options a bridge starts the game with, and the command line they produce.         |
| Attach file   | `GameAttach`      | The details a `--listen` game writes to `attach.json` for a bridge.                   |
| Description   | `GameDescription` | The game's self-description, from which the bridge builds its read and command tools. |

## Use

Parse and check a request as the game does, then tell an answer from an event as the bridge does:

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

Each line is one JSON object. Each side skips lines it cannot read (`GameRequest::parse`, `GameLine::parse`), with one
exception: the game answers a line that has a string `id` but is not a readable request (`GameRequest::read`), so a
mismatched bridge and game notice at once. The game's log file holds every record; its standard error only explains a
refused command line or a failed run.

**Request** (`GameRequest`): an id and a `kind` with its arguments.

```json
{ "id": "3f0c9a1b-3", "kind": "command", "name": "camera pose", "values": { "position": [1, 2, 3] } }
```

Kinds (`GameRequestKind`) are `read`, `command`, `describe`, `input`, `console`, `wait`, `capture` and `quit`. Ids carry
a per-channel prefix, so a late answer meant for a disconnected bridge is never taken by the next one.

**Answer** (`GameResponse`): the id, `ok`, and either a `result` or an `error` in the game's words. An optional `code`
(`GameErrorCode`) marks refusals the bridge distinguishes. `unreadable_request` marks a line with an id that is not a
request, for example `a 'pose' request is not one this game takes: unknown variant ...`.

**Event** (`GameEvent`):

```json
{ "event": "ready", "level": "<level>", "description_digest": "<16 hex digits>", "development": true }
```

- For a game launched with a `game`, `ready` is sent once the game plays and the renderer reports every sector, particle
  and texture of the level settled. Requests after it act on a running game, and captures show the whole level.
- A game started without one opens on its menu and sends `"level": null` after its first drawn frame.
- `description_digest` is the description's digest (`GameDescriptionDigest`); `development` tells whether this is a
  development run. Both are always present.

When the game's input ends, the game quits, so a dead bridge never leaves a game locking its executable. When an
attached connection ends, the bridge has left; the game keeps running.

### Bounds

`GameRequestKind::check` holds every stateless bound. The bridge runs it before sending and the game runs it again on
receipt. For `read` and `command` it covers only the shape: a non-blank name and an object of values, each at most a
console line long when written. The game checks the name and values themselves.

Limits refuse rather than clamp. Numbers must be finite, since an out-of-range `f32` would serialize as JSON `null`.
Lengths count characters, not bytes.

| Bound                                               | Limit                                           |
| --------------------------------------------------- | ----------------------------------------------- |
| Mouse counts, pointer position                      | 100,000                                         |
| Wheel step                                          | 1,000 lines                                     |
| One request's input (`GameInput::LONGEST`)          | 20 s, under the 30 s `GameRequest::ANSWER_WAIT` |
| Wait timeout                                        | 120 s                                           |
| Wait log text, level name                           | 200 characters, not empty                       |
| Console line, typed text, a call's name, its values | 32,768 characters                               |
| Key name                                            | 64 characters                                   |

A console line's bound is never below the command model's longest rest-of-line argument (`CommandKind::LONGEST_REST`),
so any line the console accepts fits on the wire.

### Request kinds

**`read`** answers a read by `name`, with `values` holding its arguments by name:
`{"id":"7","kind":"read","name":"alife","values":{"rows":50}}`. The game's description lists the reads with their
arguments (`GameDescription::reads`), and the game refuses unknown names and invalid values in the console's words. The
game defines the content of each read ([xrf-game](../../bin/xrf-game/README.md)).

**`command`** runs an exposed command by full `name`, with `values` holding its arguments by name
([Exposed commands](#exposed-commands)). The answer is a `GameConsoleResult`: the console's `lines`, plus `value` when
the command declares a typed answer. It arrives when the command answers: `camera pose` (`game_pose`) answers at the
tick that takes the actor's pose, or at once while paused or for the free camera.

**`describe`** (`{"id":"4","kind":"describe"}`) answers `GameDescribeResult`: `description`, the full `GameDescription`
exactly as `xrf-game help --json` prints it, built once at the run's start, and `development`, the run's level.

**`input`** plays steps (`GameInput`, tagged by `type`) as window events after any earlier ones, and answers with the
`delivered` count once the last step ends. `GameInput::get_length` gives each step's duration.

| Step                             | Behaviour                                                                                                                                                                                                   |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `press`, `down`, `up`            | SDL scancode names (`W`, `Grave`, `Return`, `Left Shift`). `press` holds 40 ms (`GameInput::PRESS`, four ticks), moving the actor about 4.4 cm. To walk, send `down` `W`, `wait`, `up` `W` (about 2.8 m/s). |
| `turn`                           | `dx`, `dy` mouse counts over `ms` (default 300), one motion per 10 ms tick. A count is 0.0025 rad at default sensitivity; 628 is a quarter turn right. Also turns a flying free camera.                     |
| `move`                           | Turns by the whole count in one event; with both `x` and `y` it also positions the pointer.                                                                                                                 |
| `drag`                           | From `x`, `y` to `to_x`, `to_y` with `button` over `ms` (default 300): press, move in steps at least 25 ms apart, release.                                                                                  |
| `mouse_down`, `mouse_up`         | Hold and release `button` at `x`, `y`. A drag made of them needs a wait of about 50 ms before the first move and after the last, since steps without waits arrive in one frame.                             |
| `text`, `click`, `wheel`, `wait` | Typed text, a click, a wheel step, a pause.                                                                                                                                                                 |

**`console`** runs a line as the drawer does and answers with a `GameConsoleResult`.

**`wait`** (`GameWaitRequest`) waits for one `goal` (`GameWaitUntil`):

| Goal           | Met when                                                           |
| -------------- | ------------------------------------------------------------------ |
| `tick`         | The loop reaches that tick.                                        |
| `ticks`        | That many ticks pass after the latest frame.                       |
| `game_seconds` | That much game time passes after the latest frame.                 |
| `log`          | `text` appears in a later record's message or target.              |
| `flow`         | The flow stage is `menu`, `loading` or `playing` (`GameWaitFlow`). |
| `level_loaded` | `level` (any case) is kept loaded or shown, and settled.           |
| `level_active` | `level` (any case) is shown and settled.                           |

```json
{ "id": "9", "kind": "wait", "goal": "ticks", "ticks": 10, "timeout_ms": 5000, "console": "step 10" }
```

- A later state also meets an earlier goal.
- The optional `console` line runs once the wait is armed, so the line that meets the goal goes in the same request.
  Flow and level goals count only after that line has answered.
- A met goal answers `met`, `flow`, `tick`, `timeOfDay`, `simState`, `line` and `console`.
- The wait fails at `timeout_ms` (default 30,000) and reports where it stood. It fails at once when the loop is stopped,
  or paused short of a tick or time goal.
- Log waits see only records the logger accepts, never a console line's own echo.

**`capture`** writes the next frame as a PNG in `mode` (`GameCaptureMode`): `tools` (the presented frame, default) or
`clean` (the world alone). Once written off the main thread, it answers `path`, `widthPx`, `heightPx`, `sizeBytes`, and
the `metadata` stored in the PNG's `xrf-game` text chunk.

**`quit`** quits the game like its close button.

## Launch

`GameLaunch` has one field per game command-line value a bridge may pass:

`root`, `game` (the name of a new game's definition), `load`, `mode` (`fly` or `walk`, `GameLaunchMode`), `seed`,
`difficulties` (a list of `difficulty:preset`), `replay`, `record`, `paused`, `fast_forward`, `exit_at_end`,
`save_every`, `no_cache`, `preset`, `set` (a list of `path=value`), `window_input` (`on` or `off`,
`GameLaunchWindowInput`), `draw_hidden`, `offscreen` and `development`.

- Unset fields take the game's defaults. The exception is `draw_hidden`: a windowed game gets `--draw-hidden` unless it
  is `false`.
- Development options (`mode`, `paused`) are written only when set.
- `development` writes `--development` when true and `--no-development` when false, on windowed command lines only.
  Unset, the game runs at its build's default level.
- The verb follows the fields: `replay <file>` for `replay`, else `load <file>` for `load`, else `start [seed]` for
  `game`. With none, the bare command line opens the menu.
- `is_headless` selects `verify <file>`: a replay fast-forwarded to its end with no window, settings or endpoint. Only
  the bridge sets it; no tool argument reads it, so `game_start` never requests it.

`GameLaunch::check` refuses an out-of-bound value before any process runs:

- an empty text, a path over 1,024 characters or a name over 128;
- a seed above 2^53 - 1;
- a `save_every` above 1,000,000 ticks;
- more than 64 difficulties, or one over 128 characters;
- more than 64 settings, or one over 512 characters;
- a `difficulties` entry not in `difficulty:preset` form;
- a `set` entry not in `path=value` form.

The game alone decides which options combine. It refuses a contradiction (`replay` with `game`, `verify` with `preset`)
by exiting with `GameLaunch::USAGE_EXIT_CODE` (64) before the run starts, with the reason on standard error, which a
bridge reads until `ready`.

A game started with `exit_at_end` exits at its replay's end with the verdict as its exit code:

| Code                               | Meaning                      |
| ---------------------------------- | ---------------------------- |
| 0                                  | Passed, or recorded again.   |
| 2 (`GameLaunch::PARTED_EXIT_CODE`) | Diverged from the recording. |
| 1                                  | The run failed.              |

No other exit means 2.

A windowed game told to quit exits within `GameLaunch::SHUTDOWN_LIMIT` (10 s): past it, the game logs the step its
shutdown is stuck at and exits with code 1.

`GameLaunch::create_command_line` writes the verb, then each option as one `--name=value` word, then the level and
`--mcp` for a windowed game, then `--` and the verb's own values. The game therefore starts from an argument list, never
through a shell, and a value starting with a dash stays a value. A field the verb takes no value for is written as an
option of its own name (`--seed=7` beside `load`), which the game refuses.

## Attach file

A game started with `--listen` writes `GameAttach` as JSON to `GameAttach::FILE_NAME` (`attach.json`) in its directory
and removes it on exit. The file holds the loopback `port`, a per-run `token`, the `process` id, and the
`description_digest` and `development` flag that `ready` carries. A bridge reads it to attach and sends the token first.

## Exposed commands

A command's declaration in the game names its exposure (`CommandDeclaration::EXPOSURE`, for example the call `pose` for
`camera pose`), and the description carries it as the command's `exposure`. From the description alone, the bridge lists
one tool per exposed command, named `game_<call>` (`game_pose`).

A call is a `command` request with the tool's arguments as values.

1. The bridge checks only that the arguments are an object whose names the tool's schema lists.
2. The game refuses a name its description does not expose, and values the signature refuses
   (`CommandValues::read_json`).
3. The game runs the values through `ConsoleRegistry::execute_values`, the same `run` a console line reaches.
4. The bridge returns the answer's `GameConsoleResult::value`, if any, as the call's structured content.

## Description

`GameDescription` is the game's machine-readable account of its interfaces, printed by `xrf-game help --json`.
Documentation, script annotations and agent tools are generated from it. It has a `format_version`
(`GameDescription::FORMAT_VERSION`) and one section per interface:

- **`launch`** (`GameLaunchDescription`): the bare command line's `options` (the menu run), including `--help` and
  `--version`, and its `verbs` (`GameLaunchVerbDescription`), including `help`. Each verb has `name`, `about`,
  positional `arguments` in written order, and `options`, in help order. Each option or argument has `name` (an option's
  long name), `help`, `value_name`, `possible_values`, `default`, `flag`, `required`, and `availability`
  (`GameAvailability`: `release`, or `development` for development-only options such as `--paused`).
- **`environment`** (`GameEnvironmentVariableDescription`): every environment variable the game reads, each with `name`,
  `about`, `takes` and `default`, the last two as text. A variable's value is never listed.
- **`console`** (`GameConsoleDescription`): every command a console line can run, including `help`, by full name. Each
  has `about`, `availability` (`release` or `development`), `usage`, `input` (its arguments as JSON Schema), `exposure`
  (the exposed call such as `pose`, or null), and `answer` (the typed answer's JSON Schema, or null).
- **`settings`** (`GameSettingsDescription`): the `presets`, lowest first, the `default_preset`, and every setting in
  declared order. Each has `name` (its dotted path), `schema` (JSON Schema), `unset` (the meaning of `none`, or null)
  and `defaults` (the value in each preset, as the settings file writes it).
- **`reads`** (`GameReadDescription`): every read of the running game in the game's order, each with `name`, `about` and
  `input` (its arguments as JSON Schema). Every run answers them. Reads sharing an argument name give it the same kind
  and bounds, so a bridge can merge them into one tool.
- **`script`** (`GameScriptDescription`): the native script API, with its `api_version` and a section for each side of
  the game, `simulation` alone today. A side's `functions` are in name order, each with `name`, `kind` (`condition`,
  `value` or `action`), `subject` (`none` or `entity`), `about`, `parameters` in call order, each a field, and `result`,
  a value or null. Nothing a mod adds is listed.
- **`definitions`** (`GameDefinitionKindDescription`): every kind of definition file by name. Its `parts` are the
  definition itself, then each part of it once, with the `paths` that hold it, so a part may hold itself. Each lists its
  `fields`.

A field (`GameFieldDescription`) has `name`, `about`, `default`, `required` and a `shape` (`GameFieldShape`): a `value`
or a `list` of values, each with its `schema`, `unit`, `reference` (the kind of definition it names) and `words`; or a
`part` or `records`, which name the part they hold by its first path.

The order is stable, and the description contains no path, time or machine detail. `GameDescriptionDigest::of` hashes
its canonical JSON (compact, sorted keys) with 64-bit FNV-1a, written as 16 hexadecimal digits.

The description lists the build's whole catalog in every run, so each build has one digest; a run's level travels beside
the description, never inside it. A bridge builds its tools from `help --json` at startup and asks a driven game to
`describe` itself when the digest in `ready` or the attach file differs.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-wire
```

The bridge's tests check its tool schemas against this crate's enums and bounds, and the command lines `GameLaunch`
writes against the game's pinned description. The game's tests, which link the command model too, check the console
line's bound (`bin/xrf-game/crates/xrf-game-tools/src/tests/game_control_layer.rs`).
