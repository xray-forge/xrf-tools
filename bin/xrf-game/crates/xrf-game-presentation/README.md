# xrf-game-presentation

The game's presentation: what the player sees and hears of a running game, drawn from the simulation's frames and
models and never sent back to the loop. It names the simulation's crates and the other presentation crates, never the
developer tools, the control endpoint's wire or the game's root, as its tier says
([crate tiers](../../README.md#how-it-fits-together)).

For now it holds presentation's leaves, the modules that named nothing else of the root when they moved. The rest of
presentation (the console, reads, layers, overlay, screens, input, loading and the run's play files) still lives in the
root, where those modules name each other in one cycle. That cycle moves here in the next step, after which the root
keeps only its assembly.

## Parts

Each part keeps its module path from the root, so `crate::sound::…` reads as it did there.

| Module     | Holds                                                                                                            |
| ---------- | ---------------------------------------------------------------------------------------------------------------- |
| `catalog/` | The tree's item sections as screens show them: names, categories and pictures, read off the loop.                |
| `hud/`     | The HUD's frame and models, and X-Ray's crosshair from `[hud_cursor]`, for `xrf-game-ui` to paint.               |
| `level/`   | The played level's loading picture.                                                                              |
| `save/`    | Saves and loads as play asks for them: the job writing a save off the loop's thread, the listing, asks, answers. |
| `sound/`   | Sound cues played into the world's scene, music, and the sound reading the tools show.                           |
| `weather/` | The level's weather cycle and effects, played into the world, with their readings.                               |
| `visual/`  | Visuals of online objects, the provider standing them in the world scene, and the first-person hands.            |
| `render/`  | The renderer's view: frame times, sinks, draw, pick and memory asks, and the frame's cost readings.              |
| `view/`    | The view target, the camera manager, the free flight, the jump cover and camera effects, and the view provider.  |

The root reaches every part through the types this crate re-exports at its root (`GameSound`, `GameView`,
`GameCameraManager`, `GameSaves` and the rest); nothing else is public.

## Fixtures

The `fixtures` feature serves a dependent crate's tests a silent audio server and an emptied temporary directory
(`fixtures::fixture_presentation`). Nothing in a normal build turns it on.

## Checks

Run `cargo test --locked -p xrf-game-presentation` from the repository root. The tests that compose these parts with
the root's console, layers or tools stay in the root's `src/tests/`.
