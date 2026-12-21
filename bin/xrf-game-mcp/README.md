# xrf-game-mcp

A Model Context Protocol (MCP) server over standard streams through which an agent drives, debugs and views the native
game. It starts the game built beside it (`GameChild`) or attaches to one already running (`GameAttached`). Over
either it speaks the [xrf-game-wire](../../crates/xrf-game-wire/README.md) line protocol (`GameChannel`) to the game's
[xrf-game-endpoint](../xrf-game/crates/xrf-game-endpoint/README.md).

The bridge is a separate executable, not a game subcommand, so an open agent session never blocks rebuilding
`xrf-game.exe`.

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
runs it. A launcher that copies the bridge to its own name in the same directory and runs the copy avoids this; the copy
finds the game, logs and attach file beside it. While a newer `xrf-game-mcp.exe` stands beside a running copy,
`game_start` and `game_attach` say so (`GameBridgeBuild`); reconnect the server to run it.

## Bridge tools

Every tool refuses arguments its schema does not name (`additionalProperties: false`) and names those it takes
(`McpArguments`). Tests hold the enums and bounds in the schemas of the bridge's own tools against the wire types and
constants. `game_input`, `game_console`, `game_wait` and `game_capture` parse their arguments as the matching wire
request, so bridge and game apply one check.

After its own tools the bridge lists `game_read` (`McpReadTool`), written from the reads the game's description lists
(`GameDescription::reads`), so a read added to the game needs no change here: `what` is their names, the tool's
description a line for each with what the game says of it, and the other arguments are the reads' own, each described
for every read taking it (`alife: ...; events: ...`). A call is checked against the arguments of the read it names and
sent as a `read` request; the game judges the values. A game that describes no read is offered none.

Then it lists one per command the game's description (`GameDescription`) exposes, named
`game_` and its `exposure`, the call (`game_pose` for `pose`), one whose name the bridge's own tools hold left out: its
description the command's help line, its `inputSchema` the command's `input` and its
`outputSchema` the command's `answer` (MCP 2025-06-18). At its start it runs the game built beside it with
`help --json` (`GameHelpChild`, 30 s at most); with no game built, or one that does not describe itself, it lists its
own tools alone and warns with the game's path, the reason and `cargo make build-game`. A game it starts or attaches
to tells its description's digest and its run's level (`development`) in its `ready` event or attach file; where the
digest differs from the listed one's, the bridge takes what it describes itself as (`describe`), which an attach asks
for either way, to check that the game answers. It lists the exposed commands a run
offers: every one in a development run, and before any start; in a release run only those the description marks
`release`, a call to another refused as an unknown tool. Where the pair (digest, level) changes it lists anew and sends
`notifications/tools/list_changed` after that call's answer (`tools: { listChanged: true }`). `game_start` and
`game_attach` answer with the run's level, and `game_start` `development` writes `--development` (true) or
`--no-development` (false), neither when unset. A call is a `command`
request with the tool's arguments as values: the bridge refuses only arguments that are no object or that its schema
does not name, and the game judges the values, its refusal reaching the agent as `The game refused: ...`. Tests list
from a fixture holding `camera pose` as the game's pinned description holds it.

Failures (`GameFailure`) say who failed in their first words: `The bridge refused: ` (an argument, a bound, no game, no
log, a stale attach file), `The game refused: ` (the game's own answer; one coded `unreadable_request`, a request the
game could not read, adds that this bridge and this game disagree on the protocol, `GameFailure::of_refusal`),
`The game refused its start: ` (its command line refused, with the tail of its standard error), a sentence naming a
check the game ran that did not pass (`The replay parted from its recording ...`), or a sentence naming the game when it
is lost (`The game did not answer in time: ...`, `The game exited with exit code 1 ...`,
`The attached game is gone ...`).

Both children pipe the game's standard error to a thread draining it (`GameStderrTail`), so the game never blocks on
it, keeping its last 4 KiB. A child exiting with `GameLaunch::USAGE_EXIT_CODE` (64) before `ready`, or during
`game_verify_replay`, refused its command line: the tool answers `The game refused its start: ` and that tail. The
bridge checks a start's values against their bounds alone; which options go together is the game's to judge.

| Tool                 | Does                                                                                                            |
| -------------------- | --------------------------------------------------------------------------------------------------------------- |
| `game_start`         | Starts a game (`GameLaunch`) and waits up to 300 s until it plays or its menu shows.                            |
| `game_verify_replay` | Replays a recording fast-forwarded to its end, headless by default; answers its verdict.                        |
| `game_attach`        | Attaches to a `--listen` game by its `attach.json`, checked by a `describe`.                                    |
| `game_detach`        | Leaves an attached game running, releasing its requests and input; quits a started one.                         |
| `game_read`          | Sends a `read` request; listed once a game described its reads.                                                 |
| `game_input`         | Sends an `input` request.                                                                                       |
| `game_console`       | Runs a console line; `help <command>` and `help <setting>` describe arguments and bounds.                       |
| `game_wait`          | Sends a `wait` with one goal: `tick`, `ticks`, `game_seconds`, `log`, `flow`, `level_loaded` or `level_active`. |
| `game_capture`       | Sends a `capture`; a lossless PNG at the `png` crate's fast level, about 16 MB at 4K.                           |
| `game_log`           | Reads the newest log records.                                                                                   |
| `game_errors`        | Summarizes warnings and errors since the game started.                                                          |
| `game_quit`          | Quits the game.                                                                                                 |
| `game_pose`          | Runs the exposed `camera pose` with its values; `target` optional, `free` and `fade` off.                       |

`game_start` takes the wire's `GameLaunch` fields, one per game command-line value, their bounds checked before a
process starts, and starts the game with the verb they name: `start <spawn> [seed] [difficulty]`, `load <file>`,
`replay <file>`, or none for the menu ([Launch](../../crates/xrf-game-wire/README.md#launch)). `load` opens a game from
a save file at once, and with `record` its recording starts from that save. With no `spawn`, `load` or `replay` the game
opens on its menu, and `game_console` `start <spawn>` starts a game later. Agents pass `window_input` `off` for tests,
checks and captures; a person takes input back with Ctrl+Shift+F10, and `game_read` `status` reports it as
`windowInput`. The game is started with `--draw-hidden` unless `draw_hidden` is false, so loads settle and captures
answer with its window covered, or minimised on macOS; `game_read` `status` reports it as `drawHidden`. With `offscreen`
true it opens no window at all (`--offscreen`), for a check nobody watches or a machine with no display; `status`
reports `offscreen`. `fast_forward` steps a replay's ticks back to back, to reach a recorded moment in seconds.
`no_cache` derives every load's data from the tree again, reading and keeping nothing in the game's caches.

`game_verify_replay` starts the game's `verify` on a `replay`, waits up to `timeout_s` (600 by default) for it to exit,
and answers by the exit code: 0 passed, 2 (`GameLaunch::PARTED_EXIT_CODE`) a failed call saying it parted from the
recording, either with the seconds taken and the log's lines about the replay, read from the log its process id names.
Unless `headless` is false the game runs `verify <file>` (`GameHeadlessChild`): fast-forwarded to its end with no
window, renderer, audio, settings or control endpoint, only its standard error piped, killed if dropped while running.
That is the check agents use. `headless` false runs `replay <file>` windowed as `game_start` does (`GameChild`,
`--fast-forward`, `--exit-at-end`, `--mcp`, window input off, drawn hidden), to check the windowed replay path; `preset`
and `set` go with it alone, the game refusing them beside `verify` as its start. Both children wait for their exit
through `GameExit`. Only this tool reads `headless`: `GameLaunch` never deserializes it, so `game_start` cannot ask for
it. Any other exit fails with the log's errors. With `record` the replay is recorded again with this build's digests.
With `save_every` the replay saves and loads its state back in memory every so many ticks (`--save-every`); a load that
does not put back the state saved ends the game with code 1, which fails the call with the log's errors.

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

The bridge's own records (`GameBridgeLogSetup`) never reach standard output, which carries the protocol alone: they go
to standard error, which an MCP client keeps in its server log, and to `xrf-game-mcp.<UTC start>.<process>.log` in the
same logs directory, the last 10 runs kept. `game_log` and `game_errors` never read it, as it lacks the `xrf-game.`
prefix. Without `RUST_LOG` it keeps warnings, and info from the bridge and the first line, which names the file.

### Game lifetime

A game that exits or closes its output or connection is reported gone by the next tool, with a child's exit code and
its log's panics and last errors; `game_start` can then start another. When the session's input ends, the bridge acts
as `game_detach`: attached games keep running, so reconnecting never quits a hand-started game, and started games
quit. The server answers `initialize`, `ping`, `tools/list` and `tools/call` without an async runtime.

## Checks

Run `cargo test --locked -p xrf-game-mcp` from the repository root, or `cargo make check-game` for every game crate,
the wire and this bridge included. The attach tests drive the game's real `GameEndpoint` (a dev-dependency), so a
handshake change fails on both sides. `tests/game_child_dying.rs` has no test harness: the bridge starts that
test's executable as its game with `--mcp`, which no harness accepts. `tests/bridge_streams.rs` runs a copy of the
bridge in a folder with no game, holding its standard output to the protocol and its warning to standard error and its
log.
