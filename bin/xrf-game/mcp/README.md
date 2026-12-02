# xrf-game-mcp

The native game's control endpoint, for agents to drive, debug and view the game. Two halves over one line protocol:

- **The game's side** (`GameEndpoint`), built into every game and started by an argument, never otherwise: a thread
  reads request lines into a channel the game drains between frames, waking the game through the `Waker` it was
  started with as each arrives (`GameEndpointInbox`), and answers go back a line each. What the channel carries is a
  `GameEndpointMessage`: a request, the attached bridge having left, or the starting bridge's input having ended.
  - `--mcp` (`GameEndpoint::start`): the bridge's child, over the game's standard input and output; the input ending
    quits the game.
  - `--listen` (`GameEndpoint::listen`): a game started by hand listens on a loopback port the system picks and
    writes how to attach (`GameAttach`: the port, this run's token, its process and level) to `attach.json` in its own
    folder, removed as it exits. A connection's first line must be the token, the whole line within 5 s however it
    trickles in and at most 64 bytes, else it is turned away, so no client holds the listener longer. One connection
    drives the game at a time, and one leaving quits nothing: the game is told it left, drops every request it asked
    and has not been answered, lets go of every key and button its played input holds and forgets its scheduled
    input, so the next bridge attaches to a game nobody drives.
- **The bridge** (the `xrf-game-mcp` executable), an MCP server over its own standard streams: it starts the game built
  beside it as its child (`GameChild`), or attaches to one listening (`GameAttached`), and speaks the line protocol
  over either (`GameChannel`). It is its own executable, never a subcommand of the game's, so an agent session holding
  it open never keeps `xrf-game.exe` from being built again.

## Registering the bridge

Build the game and the bridge with `cargo make build-game` (the `dev-optimized` profile, into `target/dev-optimized`),
then register the bridge with an agent as an MCP server over standard streams, named `xrf-game`. A standalone entry
runs the built executable itself, as in a project's `.mcp.json` for Claude Code:

```json
{
  "mcpServers": {
    "xrf-game": { "command": "C:/path/to/xrf-tools/target/dev-optimized/xrf-game-mcp.exe", "args": [] }
  }
}
```

What that costs: Windows refuses to overwrite an executable a process runs, and every connected session runs the
bridge, so `cargo make build-game` fails on the bridge until each session's server is stopped. A launcher that copies
the built bridge to a name of its own in the same folder and runs the copy, its standard streams handed over untouched,
removes the cost: the bridge finds the game, its logs and its attach file beside whichever copy runs, as beside the
built one. A copy keeps the built file's modified time, and while a newer build stands beside it as `xrf-game-mcp.exe`,
`game_start` and `game_attach` end their answer by saying so (`GameBridgeBuild`): a session runs the build it started
with until its server is reconnected.

## The line protocol

Each line is one JSON object (`wire`):

- A request (`GameRequest`): an id and its `kind`, with the kind's arguments beside them:
  `{"id":"3f0c9a1b-3","kind":"pose","position":[1,2,3],"target":[1,2,4]}`. Kinds (`GameRequestKind`): `read`, `pose`,
  `input`, `console` (a line run as the drawer runs it), `wait`, `capture`, `quit`. A channel's ids carry a prefix new
  to it, so an answer the game sends late to a bridge that left is never taken for the next bridge's request.
- **One check, one rule for bounds.** Every bound a request is held to that needs nothing of the game's state is
  `GameRequestKind::check`'s, which the bridge runs before it sends a request and the game runs again as it takes one,
  so both refuse the same requests in the same words. A limit always refuses, never holds a value to it, and every
  number must be finite: a value past `f32`'s range would write as JSON's `null`, a line the game cannot read. Its
  constants are the schemas' and the game's: read counts 200 (`GameReadSubject::MOST_ROWS`), a frame span above 0 and
  at most 10 s, an object id 53 bits, a pose coordinate 100 km, mouse counts 100,000, a place 100,000 pixels, a wheel
  step 1,000 lines, one request's steps 20 s in all (`GameInput::LONGEST`, under the bridge's 30 s
  `GameRequest::ANSWER_WAIT`), a wait's timeout 120 s and its log text 200 characters, a find's text 200 characters
  and never blank, a console line (a `console` request's or a wait's) 32,768 characters
  (`GameRequestKind::MOST_LINE_CHARS`), a typed text 32,768 characters (`GameInput::MOST_TEXT_CHARS`) and a key's name
  64 (`GameInput::MOST_KEY_CHARS`), each counted in characters, not bytes.
- `pose` takes `camera` (`GamePoseCamera`): `actor`, the default, a recorded command the loop takes (a walking actor
  moved with it; refused in a replay; while paused, taken once the game steps, said in `taken`), or `free`, which
  stands the game's free camera there, starting its flight where none flies, taken at once while paused and during a
  replay and never sent to the loop. The answer names `positionM`, `targetM`, the `camera` stood, the `view` followed
  and `taken`, null where it was taken at once. The game's console line `pose` stands the same through the same code,
  held to the same bounds (`GameRequestKind::check_pose`, public for it).
- `wait` (`GameWaitRequest`) waits for one goal, named by its `goal` (`GameWaitUntil`), its arguments beside it:
  `tick` (`tick`), `ticks` (`ticks` past the latest frame), `game_seconds` (`seconds` past the latest frame's game
  time) or `log` (`text` a record's message or target holds, as written, logged after the game took the request):
  `{"id":"9","kind":"wait","goal":"ticks","ticks":10,"timeout_ms":5000,"console":"step 10"}`. The game answers its own
  `timeout_ms` (30,000 unless given) as a failure naming the tick it stood at, fails a tick or time goal at once where
  the loop is paused short of it or stopped, and answers a goal met with `met`, `tick`, `timeOfDay`, `simState`, `line`
  (the record met, null for a tick or time goal) and `console` (the line's answer, null where none was run). Its
  `console` line is run once the wait is armed, so a wait and the line that meets it go in one request; a goal met
  before the line answered is held until it does, so a met wait always carries it. A log wait sees only records the
  logger takes at its levels standing, and never a console line's own echo (`xrf_game::console::line`).
- `read` answers as JSON what a developer panel shows, by its subject's `what` (`GameReadSubject`), its arguments
  beside it: `{"id":"7","kind":"read","what":"alife","rows":50}`: `status`, `alife` (`rows`), `events` (A-Life's
  history the game keeps: `after_tick`, at most 53 bits, and `rows`, the newest first), `object` (`object_id`,
  apart from the request's own `id`), `find` (`text`, not blank, 200 characters at most, and `rows`), `frame`
  (`sections`, `GameFrameSection`, all but `groups` and `graph` unless given, and the frame times summed over
  `seconds`), `weather`, `sound` (`voices`). Counts left out take the panel's own (50). What a reading holds and how
  it says a value is absent is the game's rule ([xrf-game](../game/README.md), the control layer).
- `input` carries steps (`GameInput`, each named by its `type`): `press`, `down` and `up` a key by SDL's scancode name
  (`W`, `Grave`, `Return`, `Left Shift`), `text`, `turn`, `move`, `click`, `mouse_down` and `mouse_up` a button,
  `drag`, `wheel`, and `wait`. The game delivers them to its play loop as the window's own events, after any played
  before, and answers once the last has run out, its last wait included, with how many events it `delivered`.
  - How an agent walks and turns: `down` `W`, `wait`, `up` `W` walks (the actor runs about 2.8 m/s); `press` is a
    tap, its key held four of the loop's ticks (40 ms, `GameInput::PRESS`) so a tick takes it down, which moves the
    actor about 4.4 cm, the steps after it coming once it is let go. `turn` steers, before a walk or while its key is
    held: `dx`, `dy` in mouse counts (0.0025 rad each at the default sensitivity: 628 is a quarter turn right) over
    `ms`, 300 unless given, laid out by the game as motions a tick (10 ms) apart, the first at once, the last taking
    what the others left so they sum to the turn exactly, none placing the pointer; the steps after it come once it
    ends. It turns a free camera the same way while one flies. A `game_pose` on a walking actor moves it at once and
    stops it, a key still held walking it on from standing.
  - A `move` turns by `dx` and `dy` in one event, a jump of the look: for one jump or to place the pointer. With `x`
    and `y` (both or neither, else refused) it also places the pointer, and without them leaves it where it was.
  - Steps with no wait between them fall due together and arrive in one frame, where egui reads a press and a release
    as no drag: a caller holding a button with `mouse_down` and `mouse_up` puts a wait of about 50 ms before the
    first move and after the last.
  - `drag` (`x`, `y` to `to_x`, `to_y`, a `button`, over `ms`, 300 unless given) does that itself: the game places the
    pointer, presses a step later, moves in steps 25 ms or more apart, each in a frame of its own with its own motion,
    and lets go a step after the last; the steps after it come once it let go. Each step's length is
    `GameInput::get_length`, which the check sums and the game lays out.
- An answer (`GameResponse`): the request's id, `ok`, and a `result` or an `error`. A failure is the game's reason
  alone, which the bridge says the game refused.
- An event the game sends unasked (`GameEvent`): `{"event":"ready","level":"zaton"}` once the renderer reports the
  level ready, every sector, particle and texture settled, so a capture after it shows the whole level.

Rules:

- The game's input ending quits it, so a bridge that dies leaves no game holding its executable; an attached
  connection ending is a leave, never a quit.
- Each side skips a line it cannot read.
- The game's standard error is not piped: its log file holds every record.
- A capture takes `mode` (`GameCaptureMode`): `tools`, the presented frame, unless `clean` is asked, the world alone.
  It is answered once the PNG is written, off the game's main thread, as its `path`, the picture's `widthPx` and
  `heightPx`, the file's `sizeBytes` and the `metadata` its `xrf-game` text chunk holds.

## The bridge's tools

**Arguments.** Every tool refuses an argument its schema does not name, naming those it takes, and every schema says
`additionalProperties: false`; a test holds each schema's enum lists against the names its wire type reads, and each
bound the bridge or the wire refuses past against the constant it is taken from (`minimum`, `maximum`, `maxLength`,
`maxItems`), every other number or text named as taken at any size (a wait's tick, ticks and game seconds, which its
timeout ends); a wheel's lines share `dy` with mouse counts, so its schema states the
counts' bound and says the wheel's in words. `game_read`,
`game_pose`, `game_input`, `game_console` and `game_capture` read their arguments as the wire's own request of that
kind, so the bridge
and the game hold them to the one check.

**Failures** (`GameFailure`) say who failed once, in their first words, with no second prefix: `The bridge refused: `
for what the bridge turned away before asking any game (an argument, a bound, no game driven, no log, an attach file
left over), `The game refused: ` for the game's own failed answer, in its words, and a whole sentence naming the game
for one lost on the way (`The game did not answer in time: ...`, `The game exited with exit code 2 ...`, `The attached
game is gone ...`). A test holds it.

`game_start` (`GameLaunch`: a field for each option of the game's command line, so there is one way to say each:
`root`, `level`, `mode` `fly` or `walk`, `seed`, `replay` and `record` files, `paused`, `preset`, `set` (a list of
`path=value`) and `window_input` `on` or `off`; unset, each is the game's default, flying, a seed from the clock,
running and the window's input on. Values past their bounds (paths to 1,024 characters, names to 128, a seed to 2^53 -
1, 64 settings of 512 characters each) and what the game refuses (`replay` with `record`, or with `level`, `mode` or
`seed`, which a replay takes from its recording, in the game's own words; a `set` entry that is not `path=value`; no
level and no replay) are refused before a process starts. The game is started with an argument list, each option one
`--name=value` word, never through a shell. It waits up to 300 s until the game says it is ready, and stops a game
that showed no level by then. Its text and the server's instructions teach an agent to pass `window_input` `off` for
tests, checks, measurements and captures, and to leave it on, or hand it back with `game_console "window_input on"`,
where the user plays the game; a person at the machine takes it back with Ctrl+Shift+F10, and `game_read` `status`
tells it as `windowInput`), `game_attach` (a game started by hand with `--listen`, found by its `attach.json` beside
the game's executable or in its local data; a file whose recorded process no longer runs the game is said to be left
over from a game that crashed, and left in place; the game attached to is checked by a status read), `game_detach`
(leaves an attached game running, which drops what this bridge asked and lets go of what its input held; quits a
started one), `game_read`, `game_pose`, `game_input`, `game_console` (a line run in the game's console as typed into
its drawer, answered with its lines, a refused line the game's refusal; `help draw` says how a command is written and
the values each of its words takes, `help <setting>` what a setting takes and its bounds), `game_wait` (the `wait`
request: exactly one of `tick`, `ticks`, `game_seconds` or `log`, with `timeout_ms` and `console`, refused before the
game is asked where they name none, two, or a value out of bounds; the bridge waits the timeout and its 30 s answer
wait for that request alone), `game_capture` (`mode` `tools` unless `clean`; answered once the file is written, a
lossless PNG at the `png` crate's fast level, about 16 MB at 4K), `game_log`, `game_errors` and `game_quit`.

**The logs.** `game_log` and `game_errors` read a game's `xrf-game.*.log` from disk (`GameLogs`, `bridge/log/`), so a
game that hung or crashed still has its log read, a record at a time (`xrf-logging`'s `LogRecords`), whole with its
further lines. While a game is driven, started or attached, they read the log that game's process writes, whatever
other games write beside it; with none driven, the log a mark names where it is found, else the newest. The answer's
first line says which (`Log: <path> (the driven game's, process 4120)`). `game_log` answers the newest records within
`lines` (100 unless given, 1 to 2,000, refused past them), at a least `level`, holding a `match` text (200 characters
at most); `game_errors` the warnings and errors since the game started, each panic first and whole, the rest grouped by
level, target and message with a count and the first and last stamp, errors first, 40 groups shown. Both give a `Mark:`
(`<file>@<place>`), which passed back as `after` answers only what was logged since, or says the log is another file
and reads it from its top.

A game that exits, or whose output or connection closes, is answered as gone by the next tool, a child with its exit
code, with its own log's panics and last errors, and is let go, so `game_start` starts the next. **The session's input
ending lets the game go as `game_detach` does**: an attached game plays on, so reconnecting the server after a rebuild
or ending the agent's session never quits a game the user started by hand, and a game the bridge started is quit. It
answers `initialize`, `ping`, `tools/list` and `tools/call` as the engine's own server does
(`xrf-engine/cli/mcp/McpStdioServer.ts`), with no async runtime.

## Checks

Run `cargo test --locked -p xrf-game-mcp` from the repository root, or `cargo make check-game` for every game crate.
A child dying while a request is in flight is `tests/game_child_dying.rs`, a test with no harness: the bridge starts
that test's own executable as its game, with the game's arguments, which no harness takes.
