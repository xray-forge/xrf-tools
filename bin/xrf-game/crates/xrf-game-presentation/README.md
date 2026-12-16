# xrf-game-presentation

The game's presentation: everything the player sees, hears and does in a running game on the main thread, drawn from
the simulation's frames and models and sent to the loop only as commands. It names the simulation's crates, the
server (`xrf-game-server`, whose reads its console asks) and the other presentation crates, never the developer tools,
the control endpoint's wire or the game's root, as its tier says ([crate tiers](../../README.md#how-it-fits-together)).
The root assembles a run from it: the launch plan, the tools and the window it opens.

## Parts

Each part keeps the module path it had in the root (`crate::sound::…`, `crate::console::…`), but for the run's play
files, which are `play/` here while the root's `run/` keeps the assembly.

| Module        | Holds                                                                                                            |
| ------------- | ---------------------------------------------------------------------------------------------------------------- |
| `play/`       | The play cycle: the flow between no game, the menu, a load and a game, the running game, the frame loop, timing. |
| `layer/`      | The layers each frame runs in order, their shared context and the player's input.                                |
| `console/`    | The game console over the server's, presentation's own commands, the lends a line runs against, lines in flight. |
| `read/`       | The camera's readings.                                                                                           |
| `input/`      | Key bindings, the player's actions, window input and the window takeover, the background pause.                  |
| `screen/`     | The player's screens: main menu, saves, inventory and search windows, and the player's overlay.                  |
| `overlay/`    | The one egui host over the view, with the player's half and the hooks the tools lend theirs through.             |
| `load/`       | Opening a game and travelling between levels off the main thread, with the loading view.                         |
| `screenshot/` | Screenshots as play asks for them: kind, place, ask, answer and the taker the root assembles.                    |
| `catalog/`    | The tree's item sections as screens show them: names, categories and pictures, read off the loop.                |
| `hud/`        | The HUD's frame and models, and X-Ray's crosshair from `[hud_cursor]`, for `xrf-game-ui` to paint.               |
| `level/`      | The played level's loading picture.                                                                              |
| `save/`       | Saves and loads as the server's lines ask: the job writing a save off the loop's thread, loads, the listing.     |
| `sound/`      | Sound cues played into the world's scene, music, and the sound reading the tools show.                           |
| `weather/`    | The level's weather cycle and effects, played into the world, with their readings.                               |
| `visual/`     | Visuals of online objects, the provider standing them in the world scene, and the first-person hands.            |
| `render/`     | The renderer's view: frame times, sinks, draw, pick and memory asks, and the frame's cost readings.              |
| `view/`       | The view target, the camera manager, the free flight, the jump cover and camera effects, and the view provider.  |

Every item is `pub(crate)` unless the root, `xrf-game-tools`, their tests or the `fixtures` feature need it; those are
`pub` and re-exported at the crate root (`GamePlay`, `GameConsole`, `GameLayers`, `GameSound` and the rest).
`GameConsoleState` lends its fields through methods (`find_extension`, the `with_*` runs) and holds the server's line
(`GameServerLine`), which the server's commands run in and presentation's reach the loop through (`state.server`).

## Log targets

Code logs under its module path, `xrf_game_presentation::…`, and screenshots under `xrf_game_presentation::screenshot`.
Two targets are fixed names the bridge knows: a console line's echo, `xrf_game::console::line`, which the bridge's log
wait leaves out, and window input switched, `xrf_game::control`, the bridge's session's.

## Fixtures

The `fixtures` feature serves a dependent crate's tests: view doubles, window events, a silent audio server and an
emptied temporary directory (`fixtures::fixture_presentation`), the console's lends, answers, the lines the player's
screens send and a line run against default lends (`fixtures::fixture_console`), a console played over the test game as
play holds it, over the server's test game, its commands named by its user's assembly, which a test reads back
(`fixtures::fixture_played`), and the console's reads of its registry (`GameConsole::find_availability`). It turns on
the server's fixtures, whose test game the played console runs and whose waits and read-backs its users take, and
`xrf-game-state`'s and `xrf-logging`'s, whose rules its log commands start from. Nothing in a normal build turns it on.

## Checks

Run `cargo test --locked -p xrf-game-presentation` from the repository root. Presentation's tests play its console
alone, its own commands and how it wraps the server's, whose behaviour the server's tests hold; tests that compose presentation with the tools are `xrf-game-tools`'; those of the assembled console's help, the
description or the run's assembly stay in the root's `src/tests/`.
