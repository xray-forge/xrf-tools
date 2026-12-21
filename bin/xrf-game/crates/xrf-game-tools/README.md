# xrf-game-tools

The developer tools the game is assembled with: the control endpoint's in-game side, panels and menu bar, drawing and
debug views, timing, process memory, the screenshot writer, the overlay's developer half, and the reads only the tools
answer.

As its tier requires ([crate tiers](../../README.md#crate-tiers)), it depends on presentation, the simulation crates,
the wire and the other tools crates ([xrf-game-devtools](../xrf-game-devtools/README.md),
[xrf-game-endpoint](../xrf-game-endpoint/README.md)), never on the game's root crate. Presentation holds the tools only
as trait objects that name no tool, and passes them its state:

- `GameConsoleTools`: the tools' console;
- `GameOverlayTools`: the overlay's developer half;
- `GameScreenshotTaker`: the screenshot writer.

## Assembly

`GameTools` holds the tools' typed state (`GameToolsState`: open panels, process memory). It is the single place the
root assembles the tools from, and every part it creates shares that state on the main thread.

| Method              | Creates                                                                                                    |
| ------------------- | ---------------------------------------------------------------------------------------------------------- |
| `create_console`    | The tools' console family (`GameToolsFamily`), wrapping presentation's commands and adding the tools' own. |
| `start_screenshots` | The screenshot writer.                                                                                     |
| `create_control`    | The control endpoint's layer.                                                                              |
| `create_overlay`    | The developer half in a development run; in a release run, only the console half (`GameConsoleOverlay`).   |

- The console includes every command in every run, so a release run's help lists all of them; the release console
  refuses development lines.
- `GameToolsFamily`'s line exposes the panels beside presentation's context.
- The release overlay has the drawer and its keys but no tools mode.

The root keeps the run's assembly. It builds the console, starts the endpoint, pushes `GameControlLayer` as the topmost
layer, and fills `GameScreenshotDirectories` from its directories.

## Modules

| Module          | Holds                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------ |
| `game_tools.rs` | `GameTools`, its state (`game_tools_state.rs`), and every part the root assembles over it.       |
| `console/`      | The tools' console family over presentation's, its line, and the console holding the registry.   |
| `control/`      | The control endpoint's layer: the bridge's reads, input, waits, captures and console lines.      |
| `devtools/`     | Panels and the menu bar over `xrf-game-devtools`, with their sources, requests and commands.     |
| `draw/`         | Drawing A-Life and level data into the view, the renderer's debug views, and their commands.     |
| `overlay/`      | The overlay's console half (drawer, tools keys) and the developer half (readouts, panels, menu). |
| `read/`         | Reads only the tools answer: status, presentation status, frame, drawing, weather.               |
| `screenshot/`   | The screenshot writer: jobs off the main thread, file names, PNG with metadata, directories.     |
| `timing/`       | Loop tick times, main-thread times as text, and the `timings` commands.                          |
| `memory/`       | Process memory, sampled for the status read and the graphics panel.                              |

Items are `pub(crate)` unless the root needs them. Those are `pub` and re-exported from the crate root: `GameTools`,
`GameControlLayer`, `GameWaitLog`, `GameScreenshotDirectories`.

## Declared reads

Each read the bridge can request is a file in `src/control/read/declared/`. The file starts with a unit struct
declared like a command (`CommandDeclaration`: name, answer and arguments type), followed by its implementation
(`GameReadDeclaration::run` over a `GameReadLine`). A read is not a console command, and every run answers it.

`GameReads` lists every read once. `read` requests are dispatched from that list, and the game's description is built
from it (`GameTools::list_reads`). Adding a read takes its file and one line in the list; the bridge offers it with no
other change.

- `ABOUT` and the argument docs are what an agent reads, so they state what the answer alone does not show.
- An argument with the same name as another read's must have the same kind and bounds, because the bridge merges them.
  A test enforces this.

## Log targets

Code logs under its module path, `xrf_game_tools::…`. The screenshot writer logs under
`xrf_game_presentation::screenshot` (`GameScreenshotAsk::TARGET`).

A bridge session logs under the fixed target `xrf_game::control`, the wire's `GameLaunch::LOG_TARGET`; the endpoint
writes it and the bridge's notes name it. Presentation restates it as `GameWindowInput::LOG_TARGET`.
`src/tests/game_wire_facts.rs` asserts that this and the other restated wire facts match the wire.

## Fixtures

The `fixtures` feature serves dependent crates' tests; a normal build never enables it. `fixtures::fixture_tools`
provides a saved screenshot with its metadata. The feature enables presentation's fixtures, and through them the
server's.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-tools
```

These tests play presentation's console with the tools' commands and state (presentation's `GamePlayedFixture` over
`GameTools`). Tests of the assembled console, the description and the launch plan live in the root's `src/tests/`.
