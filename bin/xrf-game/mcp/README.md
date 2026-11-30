# xrf-game-mcp

The native game's control endpoint, for agents to drive, debug and view the game. Two halves over one line protocol:

- **The game's side** (`GameEndpoint`), which the game takes behind its `mcp` feature, started by an argument and
  never otherwise: a thread reads request lines into a channel the game drains between frames, waking the game through
  the `Waker` it was started with as each arrives (`GameEndpointInbox`), and answers go back a line each.
  - `--mcp` (`GameEndpoint::start`): the bridge's child, over the game's standard input and output; the input ending
    quits the game.
  - `--listen` (`GameEndpoint::listen`): a game started by hand listens on a loopback port the system picks and
    writes how to attach (`GameAttach`: the port, this run's token, its process and level) to `attach.json` in its own
    folder, removed as it exits. A connection's first line must be the token, sent within 5 s, else it is turned
    away, so a silent one holds the listener no longer; one connection
    drives the game at a time, and one leaving quits nothing, so the next attaches.
- **The bridge** (the `xrf-game-mcp` executable), an MCP server over its own standard streams: it starts the game built
  beside it as its child (`GameChild`), or attaches to one listening (`GameAttached`), and speaks the line protocol
  over either (`GameChannel`). It is its own executable, never a subcommand of the game's, so an agent session holding
  it open never keeps `xrf-game.exe` from being built again.

## The line protocol

Each line is one JSON object (`wire`):

- A request (`GameRequest`): an id and its `kind`, with the kind's arguments beside them:
  `{"id":"3","kind":"pose","position":[1,2,3],"target":[1,2,4]}`. Kinds (`GameRequestKind`): `read`, `pose`,
  `input`, `console` (a line run as the drawer runs it), `wait`, `capture`, `quit`.
- `pose` takes `camera` (`GamePoseCamera`): `actor`, the default, a recorded command the loop takes (a walking actor
  moved with it; refused in a replay; while paused, taken once the game steps, said in `taken`), or `free`, which
  stands the game's free camera there, starting its flight where none flies, taken at once while paused and during a
  replay and never sent to the loop. The answer names the `camera` stood and the `view` followed; a coordinate that is
  no finite number within 100 km is refused by the game, and `game_pose` refuses one past `f32`'s range before it is
  sent, as it would write as JSON's `null`, a line the game cannot read.
- `wait` (`GameWaitRequest`) waits for one goal, named by its `goal` (`GameWaitUntil`), its arguments beside it:
  `tick` (`tick`), `ticks` (`ticks` past the latest frame), `game_seconds` (`seconds` past the latest frame's game
  time) or `log` (`text` a record's message or target holds, as written, logged after the game took the request,
  200 characters at most): `{"id":"9","kind":"wait","goal":"ticks","ticks":10,"timeout_ms":5000,"console":"step 10"}`.
  The game answers its own `timeout_ms` (30,000 unless given, 120,000 at most) as a failure naming the tick it stood
  at, fails a tick or time goal at once where the loop is paused short of it or stopped, and answers a goal met with
  `met`, `tick`, `timeOfDay`, `pace`, the record met as `line` and the `console` line's answer. Its `console` line is
  run once the wait is armed, so a wait and the line that meets it go in one request. A log wait sees only records
  the logger takes at its levels standing, and never a console line's own echo (`xrf_game::console::line`), its own
  line's or another's: only what the game logs otherwise meets it.
- `read` answers as JSON what a developer panel shows, by its subject's `what` (`GameReadSubject`), its arguments
  beside it: `{"id":"7","kind":"read","what":"alife","rows":50}`. `status` (level, tick, time, factor, the actor's
  `camera`, the `view` followed, `actor` or `free`, and `freeCamera` with its `speedMPerS` while one flies, A-Life's
  counts, whether a replay plays, `windowInput`, `on` or `off`, and `drawn`, the kinds the console's `draw` draws
  into the view, by name); `alife` (`rows` of online objects and squads
  nearest the player); `object` (`object_id`, apart from the request's own `id`); `frame` (`sections`,
  `GameFrameSection`, all but `groups` and `graph` unless given, and the frame times summed over `seconds`);
  `weather`; `sound` (`voices`). Counts left out
  take the panel's own (50); the game holds counts to 200 and refuses a span past what it keeps (10 s) or an id past 53
  bits. Answers are camelCase with units in field names (`distanceM`, `untilUpdateMs`, `headingDeg`), positions in
  engine space, ids as the plain number `inspect` takes.
- `input` carries steps (`GameInput`, each named by its `type`): `press`, `down` and `up` a key by SDL's scancode name
  (`W`, `Grave`, `Return`, `Left Shift`), `text`, `turn`, `move`, `click`, `mouse_down` and `mouse_up` a button,
  `drag`, `wheel`, and `wait`. The game delivers them to its play loop as the window's own events, after any played
  before, and answers once the last has run out, its last wait included. Waits, presses, turns and drags total 20 s
  at most, under the bridge's 30 s wait for an answer. `GameInput::check` refuses, in the bridge and again in the
  game, a mouse count past 100,000 either way or no finite number (one past `f32`'s range would write as `null`)
  and a place or wheel's lines that are no finite number.
  - How an agent walks and turns: `down` `W`, `wait`, `up` `W` walks (the actor runs about 2.8 m/s); `press` is a
    tap, its key held four of the loop's ticks (40 ms) so a tick takes it down, which moves the actor about 4.4 cm,
    the steps after it coming once it is let go. `turn` steers, before a walk or while its key is held: `dx`, `dy`
    in mouse counts (0.0025 rad each at the default sensitivity: 628 is a quarter turn right) over `ms`, 300 unless
    given, laid out by the game as motions a tick (10 ms) apart, the first at once, the last taking what the others
    left so they sum to the turn exactly, none placing the pointer; the steps after it come once it ends. A walk
    turned so curves by about 0.9° a tick over 1 s, where one `move` of the same counts turns the view in one frame
    and bends the path. It turns a free camera the same way while one flies. A `game_pose` on a walking actor moves it
    at once and stops it, a key still held walking it on from standing.
  - A `move` turns by `dx` and `dy` in one event, a jump of the look: for one jump or to place the pointer. With `x`
    and `y` (both or neither) it also places the pointer, and without them leaves it where it was, so a camera turn
    never sends the developer layer's pointer to the window's corner.
  - Steps with no wait between them fall due together and arrive in one frame, where egui reads a press and a release
    as no drag: a caller holding a button with `mouse_down` and `mouse_up` puts a wait of about 50 ms before the
    first move and after the last.
  - `drag` (`x`, `y` to `to_x`, `to_y`, a `button`, over `ms`, 300 unless given) does that itself: the game places the
    pointer, presses a step later, moves in steps 25 ms or more apart, each in a frame of its own with its own motion,
    and lets go a step after the last; the steps after it come once it let go.
- An answer (`GameResponse`): the request's id, `ok`, and a `result` or an `error`. A failure is the game's reason
  alone, which the bridge names as an error itself.
- An event the game sends unasked (`GameEvent`): `{"event":"ready","level":"zaton"}` once the renderer reports the
  level ready, every sector, particle and texture settled, so a capture after it shows the whole level.

Rules:

- The game's input ending quits it, so a bridge that dies leaves no game holding its executable.
- Each side skips a line it cannot read.
- The game's standard error is not piped: its log file holds every record.
- A capture is answered as the path of the PNG the game wrote.

## The bridge's tools

`game_start` (`GameLaunch`: a field for each option of the game's command line, so there is one way to say each:
`root`, `level`, `mode` `fly` or `walk`, `seed`, `replay` and `record` files, `paused`, `preset`, `set` (a list of
`path=value`) and `window_input` `on` or `off`; unset, each is the game's default, flying, a seed from the clock,
running and the window's input on. There is no free argument list: a field the tool has not, `arguments` among them,
is refused naming those it has. Values past their bounds (paths to 1,024 characters, names to 128, a seed to 2^53 - 1,
64 settings of 512 characters each) and what the game would refuse or ignore (`replay` with `record`, or with
`level`, `mode` or `seed`, which a replay takes from its recording; a `set` entry that is not `path=value`; no level
and no replay) are refused before a process starts. The game is started with an argument list, each option one
`--name=value` word, never through a shell. It waits until the game says it is ready. Its text and the server's
instructions teach an agent to pass `window_input` `off` for tests, checks, measurements and captures, and to leave it
on, or hand it back with `game_console "window_input on"`, where the user plays the game; a person at the machine
takes it back with Ctrl+Shift+F10, so a pose may move after that, and `game_read` `status` tells it as `windowInput`),
`game_attach` (a game started by hand with `--listen`, found by its `attach.json` beside the game's executable or in
its local data; a file whose recorded process no longer runs the game is said to be left over from a game that
crashed, and left in place; the game attached to is checked by a status read), `game_detach` (leaves an attached
game running; quits a started one), `game_read` (the `read` request, its arguments the subject; arguments that do not
read as one are refused before the game is asked), `game_pose` (`camera` `actor` or `free`, anything else refused
before the game is asked), `game_input`, `game_console` (a line run in the
game's console as typed into its drawer, answered with its lines, a refused line an error), `game_wait` (the `wait`
request: exactly one of `tick`, `ticks`, `game_seconds` or `log`, with `timeout_ms` and `console`, refused before
the game is asked where they name none, two, or a value out of bounds; the bridge waits the timeout and its 30 s
answer wait for that request alone), `game_capture`, `game_log`,
`game_errors` and `game_quit`. `game_log` and `game_errors` read the newest `xrf-game.*.log` from disk (`GameLogs`), so
a game that hung or crashed still has its log read, a record at a time (`xrf-logging`'s `LogRecords`), whole with its
further lines. `game_log` answers the newest records within `lines` (100, held to 2,000), at a least `level`, holding
a `match` text (200 characters at most); `game_errors` the warnings and errors since the game started, each panic
first and whole, the rest grouped by level, target and message with a count and the first and last stamp, errors
first, 40 groups shown. Both start with the log's path and a `Mark:` (`<file>@<place>`), which passed back as
`after` answers only what was logged since, or says the log is a new game's and reads it from its top. A game that
exits, or whose output or connection closes, is answered as gone by the next tool, a child with its exit code, with
its own log's panics and last errors, and is let go, so `game_start` starts the next. The input ending quits a game
still running. It answers `initialize`, `ping`, `tools/list` and
`tools/call` as the engine's own server does (`xrf-engine/cli/mcp/McpStdioServer.ts`), with no async runtime.

## Checks

Run `cargo test --locked -p xrf-game-mcp` from the repository root.
