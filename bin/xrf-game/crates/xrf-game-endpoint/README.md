# xrf-game-endpoint

The game's side of the control endpoint, which lets an agent drive, debug and view the native game. It reads requests
in the [xrf-game-wire](../../../../crates/xrf-game-wire/README.md) line protocol and writes answers and events back. The
other side is the [xrf-game-mcp](../../../xrf-game-mcp/README.md) bridge.

Every game build includes it, but it starts only with `--mcp` or `--listen`. Without them the game reads no input and
opens no port.

## Use

`GameEndpoint` runs a thread that reads request lines into a channel and wakes the game for each, so the game takes
messages between frames without polling. `answer` writes a response and `announce` writes an event, each as one line.

Every request taken and every answer sent is logged under `xrf_game_wire::GameLaunch::LOG_TARGET`
(`xrf_game::control`), with the time each answer took. Requests that change the game are logged at info, reads and
plain waits at debug, and failures at warn.

```rust,no_run
use std::task::Waker;

use xrf_game_endpoint::{GameEndpoint, GameEndpointMessage};
use xrf_game_wire::GameResponse;

let mut endpoint: GameEndpoint = GameEndpoint::start(Waker::noop().clone())?;

while let Some(message) = endpoint.take_message() {
  if let GameEndpointMessage::Request(request) = message {
    endpoint.answer(&GameResponse::fail(&request.id, "not handled in this example"));
  }
}
# Ok::<(), xrf_error::XrfError>(())
```

A `GameEndpointMessage` is a request, `Left` (an attached bridge disconnected) or `Ended` (the starting bridge's input
ended). Messages arrive in order.

## Modes

| Mode       | Function               | Behaviour                                                                                        |
| ---------- | ---------------------- | ------------------------------------------------------------------------------------------------ |
| `--mcp`    | `GameEndpoint::start`  | The game runs as the bridge's child and reads its standard input. It quits when that input ends. |
| `--listen` | `GameEndpoint::listen` | A game started by hand listens on a loopback port and writes `attach.json` to its directory.     |

With `--mcp`, a dead bridge never leaves a game running and holding its executable.

With `--listen`, `attach.json` (`GameAttach`) holds the port, a token and the process id, and is removed on exit. A
connection's first line must be the token, within 5 s and at most 64 bytes. One connection drives at a time. When it
leaves, the game drops its pending requests and releases its held input, so the next bridge finds an idle game.

What each request does is up to the game's `tools/control/` module; see [xrf-game](../../README.md#control-endpoint).

## Checks

Run `cargo test --locked -p xrf-game-endpoint` from the repository root. The bridge's attach tests also drive this
endpoint, so a handshake change fails on both sides.
