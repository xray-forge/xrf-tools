# xrf-game-tools

The developer tools the game is assembled with: the control endpoint's side in play, panels and the menu bar, drawing
and debug views, timing, process memory, the screenshot writer, the overlay's developer half and the reads only they
answer. It names presentation and the simulation's crates, the wire and the other tools crates
([xrf-game-devtools](../xrf-game-devtools/README.md), [xrf-game-endpoint](../xrf-game-endpoint/README.md)), never the
game's root, as its tier says ([crate tiers](../../README.md#how-it-fits-together)). Presentation holds the tools as
trait objects naming no tool: their console (`GameConsoleTools`), their overlay half (`GameOverlayTools`) and the
screenshot taker (`GameScreenshotTaker`), and lends them its state.

The tools' own state (`GameToolsState`: open panels, process memory) is typed and theirs. `GameTools` holds it and is
the one place the root assembles the tools from, every part it creates sharing that state on the main thread:
`create_console` wraps presentation's commands into the tools' family (`GameToolsFamily`, whose line lends the panels
beside presentation's) with the tools' own beside them, in every run, so a release run lists every command;
`start_screenshots` gives the screenshot taker and `create_control` the endpoint's layer; `create_overlay` gives the
developer half in a development run and the console's half alone (`GameConsoleOverlay`: the drawer and its keys, no
tools mode) in a release run, whose console refuses the development lines. The root keeps the run's assembly: it builds
the console, starts the endpoint and pushes `GameControlLayer` as the topmost layer, and fills
`GameScreenshotDirectories` from its directories.

## Parts

Each part keeps the module path it had below the root's `tools/` (`crate::devtools::…`, `crate::control::…`).

| Module          | Holds                                                                                                   |
| --------------- | ------------------------------------------------------------------------------------------------------- |
| `game_tools.rs` | `GameTools`: the tools' state (`game_tools_state.rs`) and every part the root assembles over it.        |
| `console/`      | The tools' console family over presentation's, its line, and the console holding the registry.          |
| `control/`      | The control endpoint's layer: the bridge's reads, input, waits, captures and console lines in play.     |
| `devtools/`     | The panels and the menu bar over `xrf-game-devtools`, their sources, asks and commands.                 |
| `draw/`         | Drawing A-Life and the level into the view, the renderer's debug views and their commands.              |
| `overlay/`      | The overlay's console half (drawer, tools' keys) and developer half over it (readouts, panels, menu).   |
| `read/`         | Reads only the tools answer: the status, the presentation's status, the frame, drawing and the weather. |
| `screenshot/`   | The screenshot taker and writer: jobs off the main thread, file names, PNG with metadata, directories.  |
| `timing/`       | The loop's tick times, the main thread's times as text and the `timings` commands.                      |
| `memory/`       | The process's memory, watched for the status and the graphics panel.                                    |

Every item is `pub(crate)` unless the root needs it; those are `pub` and re-exported at the crate root: the run's
assembly (`GameTools`, `GameControlLayer`, `GameWaitLog`, `GameScreenshotDirectories`).

## Declared reads

A read the bridge asks for is a file below `src/control/read/declared/`: a unit struct declared as a command is
(`CommandDeclaration`: its name, what it answers and its arguments' type, first in the file) and what it runs
(`GameReadDeclaration::run`, over a `GameReadLine`). It is no console command, and every run answers it. `GameReads`
lists them once: a `read` request is dispatched by the list, and the game's description is written from it
(`GameTools::list_reads`), so a new read is its file and its line there, and the bridge offers it with no change. Its
`ABOUT` and argument docs are what an agent reads, so they say what an answer does not. An argument named as another
read's takes the same kind and bounds, which a test holds, as the bridge offers both as one.

## Log targets

Code logs under its module path, `xrf_game_tools::…`, and the screenshot writer under presentation's
`xrf_game_presentation::screenshot` (`GameScreenshotAsk::TARGET`). A bridge's session logs under the fixed
`xrf_game::control`, the wire's `GameLaunch::LOG_TARGET`, which the endpoint writes and the bridge's notes name;
`src/tests/game_wire_facts.rs` holds presentation's restatement of it (`GameWindowInput::LOG_TARGET`) equal to the
wire's, with the other facts the wire restates.

## Fixtures

The `fixtures` feature serves a dependent crate's tests (`fixtures::fixture_tools`): a saved screenshot with its
metadata. It turns on presentation's fixtures, which it builds on, and with them
the server's. Nothing in a normal build turns it on.

## Checks

Run `cargo test --locked -p xrf-game-tools` from the repository root. The tools' tests play presentation's console with
the tools' commands and state (presentation's `GamePlayedFixture` over `GameTools`); tests of the run's assembled
console, the description or the launch plan stay in the root's `src/tests/`.
