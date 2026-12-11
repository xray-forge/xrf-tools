# xrf-game-endpoint

The game's side of the control endpoint, through which an agent drives, debugs and views the native game. It reads
requests in the [xrf-game-wire](../../../../crates/xrf-game-wire/README.md) line protocol and writes answers and events
back; the other side is the [xrf-game-mcp](../../../xrf-game-mcp/README.md) bridge. Every game links it, and it starts
only when the game is started with `--mcp` or `--listen`: without them the game reads no input and opens no port.

## Use

`GameEndpoint` runs a thread that reads request lines into a channel and wakes the game for each, so the game takes
messages between frames without polling. It writes each answer (`GameEndpoint::answer`) and event
(`GameEndpoint::announce`) as one line.

```rust,no_run
use std::task::Waker;

use xrf_game_endpoint::{GameEndpoint, GameEndpointMessage};
use xrf_game_wire::GameResponse;

let endpoint: GameEndpoint = GameEndpoint::start(Waker::noop().clone())?;

while let Some(message) = endpoint.take_message() {
  if let GameEndpointMessage::Request(request) = message {
    endpoint.answer(&GameResponse::fail(&request.id, "not handled in this example"));
  }
}
# Ok::<(), xrf_error::XrfError>(())
```

A `GameEndpointMessage` is a request, the attached bridge leaving (`Left`), or the starting bridge's input ending
(`Ended`), always in arrival order.

- `--mcp` (`GameEndpoint::start`): the game runs as the bridge's child and reads its standard input. It quits when that
  input ends, so a dead bridge never leaves a game holding its executable.
- `--listen` (`GameEndpoint::listen`): a game started by hand listens on a loopback port and writes `attach.json`
  (`GameAttach`) to its directory, removed on exit. A connection's first line must be the run's token, within 5 s and at
  most 64 bytes. One connection drives at a time; when it leaves, the game drops its pending requests and releases its
  held input, so the next bridge finds an undriven game.

What each request does is the game's own `control/` module ([xrf-game](../../README.md)).

## Checks

Run `cargo test --locked -p xrf-game-endpoint`. The bridge's attach tests also drive this endpoint, so a handshake
change fails on both sides.
