# xrf-game-tools

The developer tools the game is assembled with: the control endpoint's side in play, panels and the menu bar, drawing
and debug views, timing, process memory, the screenshot writer, the overlay's developer half and the reads only they
answer. It names presentation and the simulation's crates, the wire and the other tools crates
([xrf-game-devtools](../xrf-game-devtools/README.md), [xrf-game-endpoint](../xrf-game-endpoint/README.md)), never the
game's root, as its tier says ([crate tiers](../../README.md#how-it-fits-together)). The game lends the tools its state
through `GameExtensions`, deferred console effects and its overlay's hooks (`GameOverlayTools`).

`GameTools` is the one place the root assembles them from: `start` fills the extensions every run holds, `register`
adds the tools' console commands to presentation's console, and `overlay` gives the developer half in a development run
and `()` in a release run. The root keeps the run's assembly: it builds the console (`GameRun::create_console`), starts
the endpoint and pushes `GameControl` as the topmost layer, and fills `GameScreenshotDirectories` from its directories.

## Parts

Each part keeps the module path it had below the root's `tools/` (`crate::devtools::…`, `crate::control::…`).

| Module          | Holds                                                                                                   |
| --------------- | ------------------------------------------------------------------------------------------------------- |
| `game_tools.rs` | `GameTools`: the tools' extensions, console commands and overlay half, as the root assembles them.      |
| `control/`      | The control endpoint's layer: the bridge's reads, input, waits, captures and console lines in play.     |
| `devtools/`     | The panels and the menu bar over `xrf-game-devtools`, their sources, asks and commands.                 |
| `draw/`         | Drawing A-Life and the level into the view, the renderer's debug views and their commands.              |
| `overlay/`      | The overlay's developer half: the drawer, the tools' keys, readouts, panels and menu bar.               |
| `read/`         | Reads only the tools answer: the status, the presentation's status, the frame, drawing and the weather. |
| `screenshot/`   | The screenshot writer: jobs off the main thread, file names, PNG with its metadata, the directories.    |
| `timing/`       | The loop's tick times, the main thread's times as text and the `timings` commands.                      |
| `memory/`       | The process's memory, watched for the status and the graphics panel.                                    |

Every item is `pub(crate)` unless the root needs it; those are `pub` and re-exported at the crate root: the run's
assembly (`GameTools`, `GameControl`, `GameWaitLog`, `GameScreenshotDirectories`) and what the root's console tests
name (`GamePanels`, `GameDrawKind`, `GameDebugView` and the tools' commands).

## Log targets

Code logs under its module path, `xrf_game_tools::…`, and the screenshot writer under presentation's
`xrf_game_presentation::screenshot` (`GameScreenshotAsk::TARGET`). A bridge's session logs under the fixed
`xrf_game::control`, the wire's `GameLaunch::LOG_TARGET`, which the endpoint writes and the bridge's notes name;
`src/tests/game_wire_facts.rs` holds presentation's restatement of it (`GameWindowInput::LOG_TARGET`) equal to the
wire's, with the other facts the wire restates.

## Fixtures

The `fixtures` feature serves a dependent crate's tests (`fixtures::fixture_tools`): the extensions `GameTools::start`
fills and their open panels, a console line or an exposed call run against default lends, and a saved screenshot with
its metadata. It turns on presentation's fixtures, which it builds on. Nothing in a normal build turns it on.

## Checks

Run `cargo test --locked -p xrf-game-tools` from the repository root. Tests that compose the tools with the run's
console, the description or the launch plan stay in the root's `src/tests/`.
