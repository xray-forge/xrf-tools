# xrf-game-presentation

Everything the player sees, hears and does in a running game, on the main thread:

- the play cycle: the server's flow as shown, loading views, layers and timing;
- the game console, with this crate's own commands over the server's;
- key bindings, window input and player input;
- the main menu, the saves window, the HUD, the inventory and search windows, and screenshots;
- sound cues, music and weather;
- the view of the world: camera, visuals of online objects and first-person hands.

It draws from the simulation's frames and models and reaches the loop only through commands.

As its tier requires ([crate tiers](../../README.md#crate-tiers)), it depends on the simulation crates, the server and
the other presentation crates. It never depends on the developer tools, the control endpoint's wire format or the
game's root crate.

## Use

The root crate assembles a run: it adds the launch plan, the developer tools and the window, then runs `GamePlay`.

Items used by the root, `xrf-game-tools`, their tests or the `fixtures` feature are `pub` and re-exported from the
crate root, such as `GamePlay`, `GameConsole`, `GameLayers` and `GameSound`. All others are `pub(crate)`.

Console commands run on `GameConsoleState`, which exposes its fields through methods (`find_extension` and the `with_*`
helpers). Its `server` field holds the server's state for a line (`GameServerLine`). Server commands run in it, and
this crate's commands reach the loop through it.

## Log targets

Code logs under its module path, and screenshots under `xrf_game_presentation::screenshot`. The bridge relies on two
fixed targets:

- `xrf_game::console::line`: echoes of console lines, which the bridge's log wait ignores;
- `xrf_game::control`: window input switches, part of the bridge session's log.

## Fixtures

The `fixtures` feature serves the tests of dependent crates and is never enabled in a normal build. It also enables the
fixtures of `xrf-game-server`, `xrf-game-state` and `xrf-logging`.

- `fixtures::fixture_presentation`: view doubles, window events, a silent audio server and an emptied temporary
  directory.
- `fixtures::fixture_console`: console line context and answers, the lines the player's screens send, and a helper that
  runs a line against default context.
- `fixtures::fixture_played`: a console played over the server's test game, with commands from the caller's assembly.
- `GameConsole::find_availability`: the kind of run that accepts a console line.

## Checks

From the repository root:

```sh
cargo test --locked -p xrf-game-presentation
```

These tests run this crate's console without the developer tools: its own commands and how it wraps the server's.
Related tests live elsewhere:

- behaviour of the server's commands: `xrf-game-server`;
- presentation combined with the tools: `xrf-game-tools`;
- the assembled console's help, the game's description and the run's assembly: the root crate's `src/tests/`.
