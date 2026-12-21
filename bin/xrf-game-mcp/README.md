# xrf-game-mcp

A Model Context Protocol (MCP) server over standard streams that lets an agent drive, debug and view the native game.
It starts the game built beside it (`GameChild`) or attaches to a running one (`GameAttached`). Either way it talks to
the game's [xrf-game-endpoint](../xrf-game/crates/xrf-game-endpoint/README.md) over the
[xrf-game-wire](../../crates/xrf-game-wire/README.md) line protocol (`GameChannel`).

The bridge is a separate executable rather than a game subcommand, so an open agent session never blocks rebuilding
`xrf-game.exe`.

## Registering the bridge

Build the game and the bridge with `cargo make build-game` (profile `dev-optimized`, output in `target/dev-optimized`).
Then register the bridge as a standard-streams MCP server named `xrf-game`, for example in a Claude Code `.mcp.json`:

```json
{
  "mcpServers": {
    "xrf-game": { "command": "C:/path/to/xrf-tools/target/dev-optimized/xrf-game-mcp.exe", "args": [] }
  }
}
```

Windows refuses to overwrite a running executable, so `cargo make build-game` fails on the bridge while a session runs
it. To avoid this, a launcher can copy the bridge under its own name into the same directory and run the copy; the copy
still finds the game, logs and attach file beside it. When a newer `xrf-game-mcp.exe` exists beside a running copy,
`game_start` and `game_attach` report it (`GameBridgeBuild`); reconnect the server to use it.

## Tools

| Tool                 | Does                                                                                                            |
| -------------------- | --------------------------------------------------------------------------------------------------------------- |
| `game_start`         | Starts a game (`GameLaunch`) and waits up to 300 s until it plays or shows its menu.                            |
| `game_verify_replay` | Replays a recording fast-forwarded to its end, headless by default, and answers the verdict.                    |
| `game_attach`        | Attaches to a `--listen` game through its `attach.json`, checked with a `describe` request.                     |
| `game_detach`        | Leaves an attached game running, releasing its requests and input; quits a started one.                         |
| `game_read`          | Sends a `read` request; listed once a game has described its reads.                                             |
| `game_input`         | Sends an `input` request.                                                                                       |
| `game_console`       | Runs a console line; `help <command>` and `help <setting>` describe arguments and bounds.                       |
| `game_wait`          | Sends a `wait` with one goal: `tick`, `ticks`, `game_seconds`, `log`, `flow`, `level_loaded` or `level_active`. |
| `game_capture`       | Sends a `capture`; a lossless PNG at the `png` crate's fast level, about 16 MB at 4K.                           |
| `game_log`           | Reads the newest log records.                                                                                   |
| `game_errors`        | Summarizes warnings and errors since the game started.                                                          |
| `game_quit`          | Quits the game.                                                                                                 |
| `game_pose`          | Runs the exposed `camera pose`; `target` is optional, `free` and `fade` default to off.                         |

Every tool rejects arguments its schema does not list (`additionalProperties: false`) and names the ones it takes
(`McpArguments`). Tests check the enums and bounds in the bridge's own tool schemas against the wire's types and
constants. `game_input`, `game_console`, `game_wait` and `game_capture` parse their arguments as the matching wire
request, so the bridge and the game apply the same validation.

### `game_read`

`game_read` (`McpReadTool`) is built from the reads the game's description lists (`GameDescription::reads`), so a read
added to the game needs no change here.

- `what` takes the read names. The tool description has one line per read, using the game's own text.
- The other arguments are the reads' arguments, each described per read that takes it (`alife: ...; events: ...`).
- A call is checked against the named read's arguments and sent as a `read` request; the game validates the values.
- A game that describes no reads gets no `game_read`.

### Exposed commands

The bridge lists one tool per command the game's description (`GameDescription`) exposes, named `game_` plus the
command's `exposure` (`game_pose` for `pose`). An exposure that clashes with a built-in tool name is skipped. Each
tool's description is the command's help line, its `inputSchema` the command's `input`, and its `outputSchema` the
command's `answer` (MCP 2025-06-18).

**Discovery.** At startup the bridge runs the game beside it with `help --json` (`GameHelpChild`, at most 30 s). If no
game is built, or it does not describe itself, the bridge lists only its own tools and warns with the game's path, the
reason, and `cargo make build-game`.

**Run level.** A started or attached game reports its description digest and run level (`development`) in its `ready`
event or attach file. When the digest differs from the listed one, the bridge fetches the game's own description with
`describe`; an attach always does so, to confirm the game answers.

- Before any start, and in a development run, every exposed command is listed.
- In a release run only commands marked `release` are listed; calling another is refused as an unknown tool.
- When the digest or level changes, the bridge relists and sends `notifications/tools/list_changed` after that call's
  answer (`tools: { listChanged: true }`).
- `game_start` and `game_attach` answer with the run level. `game_start`'s `development` passes `--development` when
  true, `--no-development` when false, and neither when unset.

**Calls.** A call is sent as a `command` request with the tool's arguments as values. The bridge refuses only
non-object arguments and names its schema does not list. The game validates the values, and its refusal reaches the
agent as `The game refused: ...`. Tests build the list from a fixture holding `camera pose` as the game's pinned
description does.

### `game_start`

`game_start` takes the wire's `GameLaunch` fields, one per game command-line value, and checks their bounds before
starting a process. Which options combine is left to the game. The fields select the verb
([Launch](../../crates/xrf-game-wire/README.md#launch)):

- `spawn`: `start <spawn> [seed] [difficulty]`;
- `load`: opens a save at once; with `record`, the recording starts from that save;
- `replay`: `replay <file>`;
- none of these: the menu, after which `game_console` `start <spawn>` starts a game.

| Field          | Effect                                                                                                                                                 |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `window_input` | Pass `off` for tests, checks and captures. Ctrl+Shift+F10 gives input back; `status` reports `windowInput`.                                            |
| `draw_hidden`  | On unless `false` (`--draw-hidden`): loads settle and captures work while the window is covered, or minimised on macOS. `status` reports `drawHidden`. |
| `offscreen`    | Opens no window (`--offscreen`), for unattended checks or machines with no display. `status` reports `offscreen`.                                      |
| `fast_forward` | Steps a replay's ticks back to back, to reach a recorded moment in seconds.                                                                            |
| `no_cache`     | Derives every load's data from the tree again, reading and writing nothing in the game's caches.                                                       |

### `game_verify_replay`

Runs the game's replay check and waits up to `timeout_s` (default 600) for it to exit. The answer depends on the exit
code:

- 0: passed;
- 2 (`GameLaunch::PARTED_EXIT_CODE`): fails, saying the replay diverged from the recording;
- anything else: fails with the log's errors.

Both outcomes include the seconds taken and the log lines about the replay, read from the log of that process id.

- By default the game runs `verify <file>` (`GameHeadlessChild`): fast-forwarded, with no window, renderer, audio,
  settings or control endpoint. Only its standard error is piped, and it is killed if dropped while running. Agents use
  this mode.
- `headless: false` runs `replay <file>` windowed like `game_start` (`GameChild`, `--fast-forward`, `--exit-at-end`,
  `--mcp`, window input off, drawn hidden) to test the windowed replay path. `preset` and `set` are accepted only in
  this mode; the game refuses them beside `verify`.
- Only this tool reads `headless`. `GameLaunch` never deserializes it, so `game_start` cannot request it.
- `record` re-records the replay with this build's digests.
- `save_every` saves and reloads the state in memory every that many ticks (`--save-every`). A lossy load ends the game
  with code 1 and fails the call with the log's errors.

Both children wait for exit through `GameExit`.

### `game_attach` and `game_wait`

`game_attach` looks for `attach.json` beside the game executable or in its local data directory. A file whose process
no longer runs the game is reported as left over from a crash, and kept.

`game_wait` takes exactly one goal plus optional `timeout_ms` and `console`. It waits for its timeout plus the 30 s
answer timeout.

## Failures

Each failure (`GameFailure`) names who failed in its first words:

| Prefix or form                 | Meaning                                                                                                                          |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| `The bridge refused: `         | A bad argument or bound, no game, no log, or a stale attach file.                                                                |
| `The game refused: `           | The game's own answer. Code `unreadable_request` adds that bridge and game disagree on the protocol (`GameFailure::of_refusal`). |
| `The game refused its start: ` | The game rejected its command line; followed by the tail of its standard error.                                                  |
| A failed check                 | A check the game ran did not pass (`The replay parted from its recording ...`).                                                  |
| A lost game                    | `The game did not answer in time: ...`, `The game exited with exit code 1 ...`, `The attached game is gone ...`.                 |

Both child kinds drain the game's standard error on a thread (`GameStderrTail`), so the game never blocks on it, and
keep its last 4 KiB. A child that exits with `GameLaunch::USAGE_EXIT_CODE` (64) before `ready`, or during
`game_verify_replay`, rejected its command line; the tool answers `The game refused its start: ` with that tail.

## Logs

`game_log` and `game_errors` read `xrf-game.*.log` from disk record by record (`GameLogs` in `bridge/log/`, over
`xrf-logging`'s `LogRecords`), so hung or crashed games still have readable logs. They read the driven game's log if
there is one, else the log a mark names, else the newest. The first answer line says which
(`Log: <path> (the driven game's, process 4120)`).

- `game_log` returns the newest records within `lines` (default 100, range 1 to 2,000), at or above `level`,
  containing `match` (at most 200 characters).
- `game_errors` returns warnings and errors since start: each panic in full first, then up to 40 groups by level,
  target and message, with a count and first and last timestamps, errors first.

Both end with `Mark: <file>@<offset>`. Passing it back as `after` limits the answer to newer records, or reads from the
start when the log is a different file.

The bridge's own records (`GameBridgeLogSetup`) never reach standard output, which carries only the protocol. They go
to standard error, which an MCP client keeps in its server log, and to `xrf-game-mcp.<UTC start>.<process>.log` in the
same logs directory, keeping the last 10 runs. `game_log` and `game_errors` never read it, since it lacks the
`xrf-game.` prefix. Without `RUST_LOG` it keeps warnings, plus info from the bridge and the first line, which names the
file.

## Game lifetime

When a game exits or closes its output or connection, the next tool call reports it gone, with a child's exit code and
its log's panics and last errors; `game_start` can then start another. When the session's input ends, the bridge acts
as `game_detach`: attached games keep running, so reconnecting never quits a hand-started game, and started games
quit. The server answers `initialize`, `ping`, `tools/list` and `tools/call` without an async runtime.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-mcp
cargo make check-game  # every game crate, the wire and this bridge
```

- The attach tests drive the game's real `GameEndpoint` (a dev-dependency), so a handshake change fails on both sides.
- `tests/game_child_dying.rs` has no test harness: the bridge starts that test's executable as its game with `--mcp`,
  which no harness accepts.
- `tests/bridge_streams.rs` runs a copy of the bridge in a directory with no game and checks that standard output
  carries only the protocol and the warning goes to standard error and the log.
