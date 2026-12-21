# xrf-game-presentation

Everything the player sees, hears and does in a running game, on the main thread. It draws from the simulation's
frames and models and reaches the loop only through commands.

As its tier requires ([crate tiers](../../README.md#crate-tiers)), it depends on the simulation crates, the server
(`xrf-game-server`, whose reads its console uses) and the other presentation crates. It never depends on the developer
tools, the control endpoint's wire or the game's root crate. The root assembles a run from it with the launch plan,
the tools and the window.

## Modules

| Module        | Holds                                                                                                         |
| ------------- | ------------------------------------------------------------------------------------------------------------- |
| `play/`       | The play cycle: the server's flow as shown, notice handling, the running game, the frame loop, timing.        |
| `layer/`      | The layers each frame runs in order, their shared context, and player input.                                  |
| `console/`    | The game console over the server's, presentation's own commands, line context, lines in flight.               |
| `read/`       | Camera reads.                                                                                                 |
| `input/`      | Key bindings, player actions, window input and its takeover chord, the background pause.                      |
| `screen/`     | The main menu and its saves, and the player's screens over the game: HUD, open screen, its window and clicks. |
| `overlay/`    | The single egui host over the view: the player's half, and the hooks the tools draw their half through.       |
| `load/`       | Parts read beside the server's loads, and the loading view.                                                   |
| `screenshot/` | Screenshots: kind, location, request, answer, and the writer the root assembles.                              |
| `catalog/`    | The tree's item sections for screens: names, categories and icons, read off the loop thread.                  |
| `hud/`        | The HUD's frame, models and hidden parts, and the crosshair from `[hud_cursor]`, painted by `xrf-game-ui`.    |
| `level/`      | The played level's loading picture.                                                                           |
| `save/`       | Save thumbnails from the shown frame, and the Saves window's entries.                                         |
| `sound/`      | Sound cues played into the world scene, music, and the sound read the tools show.                             |
| `weather/`    | The level's weather cycle and effects, played into the world, with their reads.                               |
| `visual/`     | Visuals of online objects, the provider placing them in the world scene, and first-person hands.              |
| `render/`     | The renderer's view: frame times, sinks, draw, pick and memory requests, and per-frame cost reads.            |
| `view/`       | The view target, camera manager, free flight, jump cover, camera effects and the view provider.               |

Items are `pub(crate)` unless the root, `xrf-game-tools`, their tests or the `fixtures` feature need them; those are
`pub` and re-exported from the crate root (`GamePlay`, `GameConsole`, `GameLayers`, `GameSound` and others).

`GameConsoleState` exposes its fields through methods (`find_extension`, the `with_*` helpers). It holds the server's
line (`GameServerLine`, as `state.server`): server commands run in it, and presentation's commands reach the loop
through it.

## Log targets

Code logs under its module path, `xrf_game_presentation::…`; screenshots log under
`xrf_game_presentation::screenshot`. Two targets have fixed names the bridge relies on:

- `xrf_game::console::line`: console line echoes, which the bridge's log wait ignores;
- `xrf_game::control`: window input switches, part of the bridge session's log.

## Fixtures

The `fixtures` feature serves dependent crates' tests; a normal build never enables it. It also enables the fixtures
of the server (whose test game, waits and read-backs it uses), `xrf-game-state`, and `xrf-logging` (whose rules the log
commands start from).

- `fixtures::fixture_presentation`: view doubles, window events, a silent audio server and an emptied temporary
  directory.
- `fixtures::fixture_console`: console line context and answers, the lines the player's screens send, and running a
  line against default context.
- `fixtures::fixture_played`: a console played over the server's test game, with commands named by the caller's
  assembly, which a test can read back.
- `GameConsole::find_availability`: reads of the console's registry.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-presentation
```

These tests run presentation's console alone: its own commands and how it wraps the server's. The server's tests cover
the server commands' behaviour. Tests that combine presentation with the tools live in `xrf-game-tools`; tests of the
assembled console's help, the description and the run's assembly live in the root's `src/tests/`.
