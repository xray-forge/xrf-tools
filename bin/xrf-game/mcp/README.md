# xrf-game-mcp

The native game's control endpoint, letting agents drive, debug and view the game. It has two halves that share one
line protocol:

- **Game side** (`GameEndpoint`), built into every game and started only by an argument. A thread reads request lines
  into a channel the game drains between frames, waking the game for each (`GameEndpointInbox`); answers go back one
  line each. The channel carries `GameEndpointMessage`s: a request, the attached bridge leaving, or the starting
  bridge's input ending.
  - `--mcp` (`GameEndpoint::start`): the game runs as the bridge's child over standard input and output, and quits
    when input ends.
  - `--listen` (`GameEndpoint::listen`): a hand-started game listens on a loopback port and writes `attach.json`
    (`GameAttach`: port, per-run token, process) to its folder, removed on exit. A connection's first line must
    be the token, within 5 s and at most 64 bytes. One connection drives at a time; when it leaves, the game drops its
    pending requests and releases its held input, so the next bridge finds an undriven game.
- **Bridge** (the `xrf-game-mcp` executable): an MCP server over its own standard streams. It starts the game built
  beside it (`GameChild`) or attaches to a listening one (`GameAttached`), speaking the protocol over either
  (`GameChannel`). It is a separate executable so an open agent session never blocks rebuilding `xrf-game.exe`.

## Registering the bridge

Build the game and the bridge with `cargo make build-game` (profile `dev-optimized`, into `target/dev-optimized`), then
register the bridge as a standard-streams MCP server named `xrf-game`, for example in a Claude Code `.mcp.json`:

```json
{
  "mcpServers": {
    "xrf-game": { "command": "C:/path/to/xrf-tools/target/dev-optimized/xrf-game-mcp.exe", "args": [] }
  }
}
```

Windows refuses to overwrite a running executable, so `cargo make build-game` fails on the bridge while any session
runs it. A launcher that copies the bridge to its own name in the same folder and runs the copy avoids this; the copy
finds the game, logs and attach file beside it. While a newer `xrf-game-mcp.exe` stands beside a running copy,
`game_start` and `game_attach` say so (`GameBridgeBuild`); reconnect the server to run it.

## Line protocol

Each line is one JSON object (`wire`). Each side skips lines it cannot read. The game's standard error is not piped;
its log file holds every record.

- **Request** (`GameRequest`): an id and a `kind` with its arguments,
  `{"id":"3f0c9a1b-3","kind":"pose","position":[1,2,3],"target":[1,2,4]}`. Kinds (`GameRequestKind`) are `read`,
  `pose`, `input`, `console`, `wait`, `capture` and `quit`. Ids carry a per-channel prefix, so a late answer to a
  departed bridge is never taken by the next.
- **Answer** (`GameResponse`): the id, `ok`, and a `result` or an `error` in the game's words.
- **Event** (`GameEvent`): `{"event":"ready","level":"zaton"}`, sent once the renderer reports every sector, particle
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
| Pose coordinate                            | 100 km                                          |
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
  Omitted counts take the panel default of 50. What a reading holds is the game's rule ([xrf-game](../game/README.md)).
- **`pose`** places `camera` (`GamePoseCamera`). `actor`, the default, is a recorded loop command: it moves a walking
  actor, is refused in a replay, and while paused is taken on the next step. `free` places the free camera at once,
  also while paused or replaying. The answer holds `positionM`, `targetM`, `camera`, `view` and `taken` (null when
  taken at once). The console `pose` line uses the same bounds (`GameRequestKind::check_pose`).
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
- **`console`** runs a line as the drawer does and answers with the console's lines.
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

## Bridge tools

Every tool refuses arguments its schema does not name (`additionalProperties: false`) and names those it takes. Tests
hold each schema's enums and bounds against the wire types and constants. `game_read`, `game_pose`, `game_input`,
`game_console` and `game_capture` parse their arguments as the matching wire request, so bridge and game apply one
check.

Failures (`GameFailure`) say who failed in their first words: `The bridge refused: ` (an argument, a bound, no game,
no log, a stale attach file), `The game refused: ` (the game's own answer), or a sentence naming the game when it is
lost (`The game did not answer in time: ...`, `The game exited with exit code 2 ...`, `The attached game is gone ...`).

| Tool           | Does                                                                                      |
| -------------- | ----------------------------------------------------------------------------------------- |
| `game_start`   | Starts a game (`GameLaunch`) and waits up to 300 s for it to stand ready.                 |
| `game_attach`  | Attaches to a `--listen` game by its `attach.json`, checked with a status read.           |
| `game_detach`  | Leaves an attached game running, releasing its requests and input; quits a started one.   |
| `game_read`    | Sends a `read` request.                                                                   |
| `game_pose`    | Sends a `pose` request.                                                                   |
| `game_input`   | Sends an `input` request.                                                                 |
| `game_console` | Runs a console line; `help <command>` and `help <setting>` describe arguments and bounds. |
| `game_wait`    | Sends a `wait` with one goal: `tick`, `ticks`, `game_seconds`, `log` or `flow`.           |
| `game_capture` | Sends a `capture`; a lossless PNG at the `png` crate's fast level, about 16 MB at 4K.     |
| `game_log`     | Reads the newest log records.                                                             |
| `game_errors`  | Summarizes warnings and errors since the game started.                                    |
| `game_quit`    | Quits the game.                                                                           |

`game_start` has one field per game command-line option: `root`, `spawn` (passed as `--start`), `mode` (`fly` or
`walk`), `seed`, `replay`, `record`, `paused`, `preset`, `set` (a list of `path=value`) and `window_input` (`on` or
`off`). Unset fields take the game's defaults; with neither `spawn` nor `replay` the game opens on its menu, and
`game_console` `start <spawn>` starts a game later. Bounds (paths 1,024 characters, names 128, seed 2^53 - 1, 64
settings of 512 characters) and the game's own refusals (`replay` with `record`, `spawn`, `mode` or `seed`; `seed`,
`record` or `paused` with no game started; a malformed `set`) are checked before a process starts. Options pass as `--name=value` arguments, never through a shell. Agents pass
`window_input` `off` for tests, checks and captures; a person takes input back with Ctrl+Shift+F10, and
`game_read` `status` reports it as `windowInput`.

`game_attach` finds `attach.json` beside the game executable or in its local data. A file whose process no longer runs
the game is reported as left over from a crash and kept.

`game_wait` takes exactly one goal plus optional `timeout_ms` and `console`, and waits for its timeout plus the 30 s
answer wait.

### Logs

`game_log` and `game_errors` read `xrf-game.*.log` from disk (`GameLogs`, `bridge/log/`), record by record
(`xrf-logging`'s `LogRecords`), so hung or crashed games still have readable logs. With a driven game they read that
process's log; otherwise the log a mark names, else the newest. The answer's first line says which
(`Log: <path> (the driven game's, process 4120)`).

- `game_log` answers the newest records within `lines` (100 by default, 1 to 2,000), at a minimum `level`, containing
  `match` (at most 200 characters).
- `game_errors` answers warnings and errors since start: each panic whole first, then up to 40 groups by level, target
  and message with a count and first and last stamps, errors first.

Both end with a `Mark:` (`<file>@<offset>`); passed back as `after`, it limits the answer to newer records, or reads
from the top when the log is another file.

### Game lifetime

A game that exits or closes its output or connection is reported gone by the next tool, with a child's exit code and
its log's panics and last errors; `game_start` can then start another. When the session's input ends, the bridge acts
as `game_detach`: attached games keep running, so reconnecting never quits a hand-started game, and started games
quit. The server answers `initialize`, `ping`, `tools/list` and `tools/call` like the engine's
(`xrf-engine/cli/mcp/McpStdioServer.ts`), without an async runtime.

## Checks

Run `cargo test --locked -p xrf-game-mcp` from the repository root, or `cargo make check-game` for every game crate.
`tests/game_child_dying.rs` has no test harness: the bridge starts that test's executable as its game with `--mcp`,
which no harness accepts.
