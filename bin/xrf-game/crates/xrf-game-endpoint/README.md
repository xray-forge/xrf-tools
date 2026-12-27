# xrf-game-endpoint

The game's side of the control endpoint, which lets an agent drive, debug and view the native game. It reads requests
in the [xrf-game-wire](../../../../crates/xrf-game-wire/README.md) line protocol and writes answers and events back. The
other side is the [xrf-game-mcp](../../../xrf-game-mcp/README.md) bridge.

Every game build includes it, but it starts only with `--mcp` or `--listen`. Without them the game reads no input and
opens no port.

## Use

`GameEndpoint` runs a thread that reads request lines into a channel and wakes the game for each, so the game takes
messages between frames without polling. `answer` writes a response and `announce_ready` writes the `ready` event,
each as one line.

The game answers `describe` with the `GameDescribeResult` that the endpoint holds (`get_described`): the game's
`GameDescription`, and whether the run is a development run. The `ready` event and the attach file carry that flag and
the description's digest, so a bridge requests the description only when its copy differs.

Every request taken and every answer sent is logged under `xrf_game_wire::GameLaunch::LOG_TARGET`
(`xrf_game::control`), with the time each answer took:

- requests that change the game at info;
- reads, the description and plain waits at debug;
- failures at warn.

```rust,no_run
use std::task::Waker;

use xrf_game_endpoint::{GameEndpoint, GameEndpointMessage};
use xrf_game_wire::{
  GameConsoleDescription, GameDescribeResult, GameDescription, GameLaunchDescription, GameResponse,
  GameScriptDescription,
};

let described: GameDescribeResult = GameDescribeResult {
  description: GameDescription::new(
    GameLaunchDescription { options: Vec::new(), verbs: Vec::new() },
    GameConsoleDescription { commands: Vec::new() },
    Vec::new(),
    GameScriptDescription::default(),
  ),
  is_development: false,
};
let mut endpoint: GameEndpoint = GameEndpoint::start(described, Waker::noop().clone())?;

while let Some(message) = endpoint.take_message() {
  if let GameEndpointMessage::Request(request) = message {
    endpoint.answer(&GameResponse::fail(&request.id, "not handled in this example"));
  }
}
# Ok::<(), xrf_error::XrfError>(())
```

Messages arrive in order. A `GameEndpointMessage` is one of:

- `Request`, a request to answer by id;
- `Unreadable`, the refusal of a line that has an id but is not a request this game reads, for the game to send as is;
- `Left`, an attached bridge disconnected;
- `Ended`, the starting bridge's input ended.

A line without an id is logged and skipped.

## Modes

| Mode       | Function               | Behaviour                                                                                        |
| ---------- | ---------------------- | ------------------------------------------------------------------------------------------------ |
| `--mcp`    | `GameEndpoint::start`  | The game runs as the bridge's child and reads its standard input. It quits when that input ends. |
| `--listen` | `GameEndpoint::listen` | A game started by hand listens on a loopback port and writes `attach.json` to its directory.     |

With `--mcp`, a dead bridge never leaves a game running and holding its executable.

With `--listen`, `attach.json` (`GameAttach`) holds the port, a token, the process id, the description's digest and the
development flag. It is removed on exit.

- A connection's first line must be the token, within 5 s and at most 64 bytes.
- One connection drives at a time. When it leaves, the game drops its pending requests and releases its held input, so
  the next bridge finds an idle game.

The `control` module of [xrf-game-tools](../xrf-game-tools/README.md) decides what each request does; see
[xrf-game](../../README.md#control-endpoint).

## Checks

Run `cargo test --locked -p xrf-game-endpoint` from the repository root. The bridge's attach tests also drive this
endpoint, so a handshake change fails on both sides.
