# xrf-game-tools

Developer tools of the game: the in-game side of the control endpoint, panels and the menu bar, drawing and debug
views, timings, process memory, the screenshot writer and the overlay's developer half.

As its tier requires ([crate tiers](../../README.md#crate-tiers)), it depends on presentation, the simulation crates,
the wire and the other tools crates ([xrf-game-devtools](../xrf-game-devtools/README.md),
[xrf-game-endpoint](../xrf-game-endpoint/README.md)), never on the game's root crate. Presentation names no tool. It
passes its state to them through three traits:

- `GameConsoleTools`: the console;
- `GameOverlayTools`: the overlay's developer half;
- `GameScreenshotTaker`: the screenshot writer.

## Assembly

The root assembles the tools from `GameTools`. Every part it creates shares one typed state on the main thread
(`GameToolsState`: open panels and process memory).

| Method              | Creates                                                                                                     |
| ------------------- | ----------------------------------------------------------------------------------------------------------- |
| `create_console`    | The console (`GameToolsFamily`): presentation's commands and the tools' own, whose line exposes the panels. |
| `start_screenshots` | The screenshot writer.                                                                                      |
| `create_control`    | The control endpoint's layer.                                                                               |
| `create_overlay`    | The developer half in a development run, only its console half (`GameConsoleOverlay`) in a release run.     |

- Every run registers every command, so a release run's help lists them all; its console refuses development lines.
- The release overlay has the drawer and its keys, but no tools mode.

The root builds the console, starts the endpoint, pushes `GameControlLayer` as the topmost layer and fills
`GameScreenshotDirectories` from its directories. Only the items it needs are `pub`, re-exported from the crate root:
`GameTools`, `GameControlLayer`, `GameWaitLog` and `GameScreenshotDirectories`.

## Declared reads

Each read the bridge can request is a file in `src/control/read/declared/`. The file has a unit struct declared like a
command (`CommandDeclaration`: name, answer and arguments type) and its implementation (`GameReadDeclaration::run` over
a `GameReadLine`). A read is not a console command, and every run answers it.

`GameReads` lists every read once. `read` requests are dispatched from that list, and the game's description is built
from it (`GameTools::list_reads`). A new read takes its file and one line in the list; the bridge then offers it with
no other change.

- Agents read `ABOUT` and the argument docs, so these state what the answer alone does not show.
- Arguments that share a name across reads must have the same kind and bounds, because the bridge merges them. A test
  checks this.

## Log targets

Code logs under its module path, `xrf_game_tools::…`. The screenshot writer logs under
`xrf_game_presentation::screenshot` (`GameScreenshotRequest::TARGET`).

A bridge session logs under the fixed target `xrf_game::control`, the wire's `GameLaunch::LOG_TARGET`. The endpoint
writes it, the bridge's notes name it, and presentation restates it as `GameWindowInput::LOG_TARGET`.
`src/tests/game_wire_facts.rs` checks that this and the other restated wire facts match the wire.

## Fixtures

The `fixtures` feature serves dependent crates' tests; a normal build never enables it. `fixtures::fixture_tools`
provides a saved screenshot with its metadata. The feature also enables presentation's fixtures, and through them the
server's.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-tools
```

These tests run presentation's console with the tools' commands and state (presentation's `GamePlayedFixture` over
`GameTools`). Tests of the assembled console, the description and the launch plan live in the root's `src/tests/`.
