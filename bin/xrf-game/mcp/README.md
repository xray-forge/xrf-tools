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
  `{"id":"3","kind":"pose","position":[1,2,3],"target":[1,2,4]}`. Kinds (`GameRequestKind`): `status`, `pose`,
  `input`, `console` (a line run as the drawer runs it), `capture`, `quit`.
- `input` carries steps (`GameInput`, each named by its `type`): `press`, `down` and `up` a key by SDL's scancode name
  (`W`, `Grave`, `Return`, `Left Shift`), `text`, `move`, `click`, `mouse_down` and `mouse_up` a button, `drag`,
  `wheel`, and `wait`. The game delivers them to its play loop as the window's own events, after any played before,
  and answers once the last has run out, its last wait included. Waits and drags total 20 s at most, under the
  bridge's 30 s wait for an answer.
  - A `move` turns by `dx` and `dy`; with `x` and `y` (both or neither) it also places the pointer, and without them
    leaves it where it was, so a camera turn never sends the developer layer's pointer to the window's corner.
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

`game_start` (a tree's `root` and a `level`, more arguments optional; waits until the game says it is ready),
`game_attach` (a game started by hand with `--listen`, found by its `attach.json` beside the game's executable or in
its local data; a file whose recorded process no longer runs the game is said to be left over from a game that
crashed, and left in place), `game_detach` (leaves an attached game running; quits a started one), `game_status`,
`game_pose`, `game_input`, `game_console` (a line run in the game's console as typed into its drawer, answered with its
lines, a refused line an error), `game_capture`, `game_log` and `game_quit`. `game_log` reads the
newest `xrf-game.*.log` from disk (`GameLogs`), so a game that hung or crashed still has its log read. The input ending
quits a game still running. It answers `initialize`, `ping`, `tools/list` and `tools/call` as the engine's own server does
(`xrf-engine/cli/mcp/McpStdioServer.ts`), with no async runtime.

## Checks

Run `cargo test --locked -p xrf-game-mcp` from the repository root.
